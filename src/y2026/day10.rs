use crate::common;

/// Sépare l'entrée en régions : des lignes non vides, groupées et séparées
/// par des lignes vides.
fn parse_regions(data: &str) -> Vec<Vec<Vec<char>>> {
    let mut regions: Vec<Vec<Vec<char>>> = Vec::new();
    let mut current: Vec<Vec<char>> = Vec::new();
    for line in data.lines() {
        if line.trim().is_empty() {
            if !current.is_empty() {
                regions.push(std::mem::take(&mut current));
            }
        } else {
            current.push(line.chars().collect());
        }
    }
    if !current.is_empty() {
        regions.push(current);
    }
    regions
}

/// Distances de BFS depuis la tuile (sr, sc) : chaque case accessible par
/// des chemis (`.`), des robots (`@`) ou des abris (`S`) ; `-1` si
/// inatteignable (cristal `#` ou hors région).
fn bfs(grid: &[Vec<char>], sr: usize, sc: usize) -> Vec<Vec<i32>> {
    let rows = grid.len();
    let cols = grid[0].len();
    let mut dist = vec![vec![-1i32; cols]; rows];
    let mut queue = vec![(sr, sc)];
    dist[sr][sc] = 0;
    let mut head = 0;
    while head < queue.len() {
        let (r, c) = queue[head];
        head += 1;
        for (dr, dc) in [(-1i32, 0), (1, 0), (0, -1), (0, 1)] {
            let (nr, nc) = (r as i32 + dr, c as i32 + dc);
            if nr < 0 || nr >= rows as i32 || nc < 0 || nc >= cols as i32 {
                continue;
            }
            let (nr, nc) = (nr as usize, nc as usize);
            if grid[nr][nc] != '#' && dist[nr][nc] == -1 {
                dist[nr][nc] = dist[r][c] + 1;
                queue.push((nr, nc));
            }
        }
    }
    dist
}

/// Minimum d'instructions d'une région : chaque robot devant finir dans son
/// propre abri, c'est un problème d'affectation min-coût. Avec peu de
/// robots par région, on résout par programmation dynamique sur un masque
/// de bits : `dp[mask]` = coût minimum pour affecter les `count_ones(mask)`
/// premiers robots aux abris indiqués par `mask`.
fn region_min(region: &[Vec<char>]) -> i64 {
    let mut robots = Vec::new();
    let mut shelters = Vec::new();
    for (r, row) in region.iter().enumerate() {
        for (c, &tile) in row.iter().enumerate() {
            match tile {
                '@' => robots.push((r, c)),
                'S' => shelters.push((r, c)),
                _ => {}
            }
        }
    }
    assert_eq!(
        robots.len(),
        shelters.len(),
        "un abri par robot attendu dans la région"
    );
    let n = robots.len();

    // cost[i][j] : distance du robot i à l'abri j (BFS depuis chaque abri).
    let mut cost = vec![vec![i64::MAX; n]; n];
    for j in 0..n {
        let dist = bfs(region, shelters[j].0, shelters[j].1);
        for i in 0..n {
            let d = dist[robots[i].0][robots[i].1];
            if d >= 0 {
                cost[i][j] = d as i64;
            }
        }
    }

    let full = 1usize << n;
    let mut dp = vec![i64::MAX; full];
    dp[0] = 0;
    for mask in 0..full {
        if dp[mask] == i64::MAX {
            continue;
        }
        let i = mask.count_ones() as usize; // robot à affecter ensuite
        if i == n {
            continue;
        }
        for j in 0..n {
            if mask >> j & 1 != 0 || cost[i][j] == i64::MAX {
                continue;
            }
            let next = mask | (1 << j);
            let value = dp[mask] + cost[i][j];
            if value < dp[next] {
                dp[next] = value;
            }
        }
    }

    let best = dp[full - 1];
    assert_ne!(best, i64::MAX, "un robot ne peut atteindre aucun abri");
    best
}

/// Partie 1 — produit, sur toutes les régions, du minimum d'instructions
/// nécessaire pour déplacer chaque robot vers son propre abri.
fn part1(data: &str) -> u64 {
    let mut product: u64 = 1;
    for region in parse_regions(data) {
        product *= region_min(&region) as u64;
    }
    product
}

// ---------------------------------------------------------------------------
// Partie 2 — mode diffusion : un même mot d'instructions est envoyé à tous
// les robots d'une région. Chaque robot avance dans cette direction s'il le
// peut (voisine dans la carte), sinon il reste sur place — y compris depuis
// un abri (il peut alors en repartir !). Objectif : tous les robots sur un
// abri à la fin du mot ; minimum par région, produit sur les régions.
//
// Robot et abri d'un même composant connexe sont isolés des autres robots :
// les collisions sont donc impossibles, et chaque robot évolue comme si de
// rien n'était. Le problème devient une recherche dans l'espace produit des
// positions (un état = la position locale de chaque robot).
//
// - Espace produit petit (≤ quelques millions d'états) : BFS direct.
// - Espace énorme (région à 12 robots : 17¹² états !) : A* guidé par une
//   « base de données de motifs » — la distance exacte pour chaque
//   sous-ensemble de 4 robots. Admissible et consistante : tout mot solution
//   de la région est solution de chaque sous-ensemble. Et le max sur les
//   quadruplets domine les sous-ensembles plus petits (un mot solution d'un
//   grand ensemble l'est aussi pour ses sous-ensembles). Pour n ≤ 4 le
//   sous-ensemble est la région entière : l'heuristique est exacte.
// ---------------------------------------------------------------------------

/// Valeur sentinelle : aucune voisine dans cette direction.
const NO_TILE: u16 = u16::MAX;

/// Un groupe : un robot, son abri et le labyrinthe (composant connexe de
/// tuiles non-cristal) qui les contient. Positions = index locaux dans `nbr`.
struct Group {
    /// `nbr[tuile][lettre]` (0=UP, 1=DOWN, 2=LEFT, 3=RIGHT) : voisine
    /// locale, ou `NO_TILE` — le robot reste alors sur place.
    nbr: Vec<[u16; 4]>,
    start: usize,
    goal: usize,
}

/// Directions : UP, DOWN, LEFT, RIGHT.
const DIRS4: [(i32, i32); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

/// Extrait les groupes d'une région : chaque composant connexe de tuiles
/// non-cristal contient un robot et son abri.
fn groups(region: &[Vec<char>]) -> Vec<Group> {
    let rows = region.len();
    let cols = region[0].len();
    let mut seen = vec![vec![false; cols]; rows];
    let mut out = Vec::new();

    for r in 0..rows {
        for c in 0..cols {
            if region[r][c] == '#' || seen[r][c] {
                continue;
            }
            // Flood fill du composant connexe.
            let mut comp: Vec<(usize, usize)> = Vec::new();
            let mut index: std::collections::HashMap<(usize, usize), usize> =
                std::collections::HashMap::new();
            let mut robot = None;
            let mut shelter = None;
            let mut head = 0;
            comp.push((r, c));
            index.insert((r, c), 0);
            seen[r][c] = true;
            match region[r][c] {
                '@' => robot = Some(0),
                'S' => shelter = Some(0),
                _ => {}
            }
            while head < comp.len() {
                let (cr, cc) = comp[head];
                head += 1;
                for &(dr, dc) in DIRS4.iter() {
                    let nr = cr as i32 + dr;
                    let nc = cc as i32 + dc;
                    if nr < 0 || nc < 0 || nr >= rows as i32 || nc >= cols as i32 {
                        continue;
                    }
                    let (nr, nc) = (nr as usize, nc as usize);
                    if region[nr][nc] == '#' || seen[nr][nc] {
                        continue;
                    }
                    seen[nr][nc] = true;
                    let li = comp.len();
                    comp.push((nr, nc));
                    index.insert((nr, nc), li);
                    match region[nr][nc] {
                        '@' => robot = Some(li),
                        'S' => shelter = Some(li),
                        _ => {}
                    }
                }
            }

            let Some(start) = robot else {
                continue; // composant sans robot : sans intérêt
            };
            let Some(goal) = shelter else {
                panic!("un robot sans abri accessible dans sa région");
            };

            // Adjacences locales : seule la voisine du même composant compte
            // (cristal ou tuile d'un autre composant → `NO_TILE`).
            let mut nbr = vec![[NO_TILE; 4]; comp.len()];
            for (li, &(cr, cc)) in comp.iter().enumerate() {
                for (d, &(dr, dc)) in DIRS4.iter().enumerate() {
                    let nr = cr as i32 + dr;
                    let nc = cc as i32 + dc;
                    if nr < 0 || nc < 0 || nr >= rows as i32 || nc >= cols as i32 {
                        continue;
                    }
                    if let Some(&ni) = index.get(&(nr as usize, nc as usize)) {
                        nbr[li][d] = ni as u16;
                    }
                }
            }
            out.push(Group { nbr, start, goal });
        }
    }
    out
}

/// Radix mixte de l'espace produit : `strides[i]` = pas de la position du
/// robot i, `space` = nombre total d'états.
fn pack_strides(groups: &[Group]) -> (Vec<u64>, u64) {
    let mut strides = Vec::with_capacity(groups.len());
    let mut space = 1u64;
    for g in groups {
        strides.push(space);
        space *= g.nbr.len() as u64;
    }
    (strides, space)
}

/// Applique un mot à tous les groupes ; `true` si tous les robots finissent
/// sur leur abri.
fn simulate(groups: &[Group], word: &[char]) -> bool {
    let mut pos: Vec<usize> = groups.iter().map(|g| g.start).collect();
    for &c in word {
        let di = match c {
            'U' => 0,
            'D' => 1,
            'L' => 2,
            'R' => 3,
            _ => unreachable!(),
        };
        for (i, g) in groups.iter().enumerate() {
            let np = g.nbr[pos[i]][di];
            if np != NO_TILE {
                pos[i] = np as usize;
            }
        }
    }
    pos.iter().zip(groups.iter()).all(|(&p, g)| p == g.goal)
}

/// BFS exact sur l'espace produit (petits espaces uniquement) : premier
/// niveau atteignant l'état « tous aux abris ».
fn solve_bfs(groups: &[Group]) -> u64 {
    let n = groups.len();
    let (strides, space) = pack_strides(groups);
    let start: u64 = groups
        .iter()
        .enumerate()
        .map(|(i, g)| g.start as u64 * strides[i])
        .sum();
    let goal: u64 = groups
        .iter()
        .enumerate()
        .map(|(i, g)| g.goal as u64 * strides[i])
        .sum();

    let mut visited = vec![false; space as usize];
    let mut frontier = vec![start];
    visited[start as usize] = true;
    let mut depth = 0u64;

    while !frontier.is_empty() {
        let mut next: Vec<u64> = Vec::new();
        for &state in &frontier {
            for c in 0..4 {
                let mut ns = state;
                for i in 0..n {
                    let pos = (state / strides[i]) % groups[i].nbr.len() as u64;
                    let np = groups[i].nbr[pos as usize][c];
                    if np != NO_TILE {
                        // Le robot avance ; sinon il reste sur place.
                        ns = ns.wrapping_add((np as u64).wrapping_sub(pos).wrapping_mul(strides[i]));
                    }
                }
                if !visited[ns as usize] {
                    visited[ns as usize] = true;
                    if ns == goal {
                        return depth + 1;
                    }
                    next.push(ns);
                }
            }
        }
        frontier = next;
        depth += 1;
    }
    panic!("aucun mot ne met tous les robots à l'abri");
}

/// Table exacte d'un sous-ensemble de robots : `dist[état]` = longueur du
/// mot minimal amenant les robots du sous-ensemble (dans l'ordre `subset`)
/// de leur position locale `état` (radix mixte) vers leurs abris.
///
/// Construite par BFS à l'envers depuis l'état-but : les préimages d'un
/// état sous une lettre se déduisent robot par robot — soit il « vient de »
/// la voisine dans la direction opposée (il a bougé), soit il « restait »
/// sur place (bloqué par la lettre).
struct Table {
    subset: Vec<usize>,
    strides: Vec<u64>,
    dist: Vec<u16>,
}

fn build_table(groups: &[Group], subset: &[usize]) -> Table {
    let k = subset.len();
    let sizes: Vec<u64> = subset.iter().map(|&i| groups[i].nbr.len() as u64).collect();
    let mut strides = vec![0u64; k];
    let mut space = 1usize;
    for j in 0..k {
        strides[j] = space as u64;
        space *= sizes[j] as usize;
    }

    let mut dist = vec![u16::MAX; space];
    let goal_state: u64 = subset
        .iter()
        .enumerate()
        .map(|(j, &i)| groups[i].goal as u64 * strides[j])
        .sum();
    dist[goal_state as usize] = 0;

    let mut queue = vec![goal_state];
    let mut head = 0;
    while head < queue.len() {
        let y = queue[head];
        head += 1;
        let d = dist[y as usize];
        for c in 0..4 {
            // Options de préimage par robot : « déplacé » (la voisine dans
            // la direction opposée existe — le robot vient d'arriver) et
            // « resté » (bloqué par la lettre c). Aucune option pour un
            // robot → aucune préimage sous cette lettre.
            let mut opts: Vec<(u16, u16, u8)> = Vec::with_capacity(k);
            let mut total = 1usize;
            for j in 0..k {
                let yj = ((y / strides[j]) % sizes[j]) as usize;
                let g = &groups[subset[j]];
                let mut cnt = 0u8;
                let mut o0 = 0u16;
                let mut o1 = 0u16;
                let moved = g.nbr[yj][c ^ 1]; // direction opposée : c ↔ c^1
                if moved != NO_TILE {
                    o0 = moved;
                    cnt += 1;
                }
                if g.nbr[yj][c] == NO_TILE {
                    if cnt == 0 {
                        o0 = yj as u16;
                    } else {
                        o1 = yj as u16;
                    }
                    cnt += 1;
                }
                if cnt == 0 {
                    total = 0;
                    break;
                }
                opts.push((o0, o1, cnt));
                total *= cnt as usize;
            }
            if total == 0 {
                continue;
            }
            // Produit cartésien des options (radix mixte).
            for combo in 0..total {
                let mut x = 0u64;
                let mut m = combo;
                for (j, &(o0, o1, cnt)) in opts.iter().enumerate() {
                    let pick = if cnt == 2 && m % 2 == 1 { o1 } else { o0 };
                    m /= cnt as usize;
                    x += pick as u64 * strides[j];
                }
                if dist[x as usize] == u16::MAX {
                    dist[x as usize] = d + 1;
                    queue.push(x);
                }
            }
        }
    }
    Table {
        subset: subset.to_vec(),
        strides,
        dist,
    }
}

/// A* guidé par la base de motifs : h = max des distances exactes des
/// sous-ensembles de `PATTERN` robots (pour n ≤ PATTERN, c'est la région
/// entière : h est alors exacte). Renvoie (longueur, mot).
fn solve_astar(groups: &[Group], pattern: usize) -> (u64, Vec<char>) {
    let n = groups.len();

    // Tables : tous les sous-ensembles de `pattern` robots.
    let mut tables = Vec::new();
    for mask in 0..(1u32 << n) {
        if mask.count_ones() != pattern as u32 {
            continue;
        }
        let subset: Vec<usize> = (0..n).filter(|&i| mask >> i & 1 != 0).collect();
        tables.push(build_table(groups, &subset));
    }

    let (strides, space) = pack_strides(groups);
    assert!(space <= u64::MAX / 4, "espace produit trop grand");
    let sizes: Vec<u64> = groups.iter().map(|g| g.nbr.len() as u64).collect();

    let start: u64 = groups
        .iter()
        .enumerate()
        .map(|(i, g)| g.start as u64 * strides[i])
        .sum();
    let goal: u64 = groups
        .iter()
        .enumerate()
        .map(|(i, g)| g.goal as u64 * strides[i])
        .sum();

    // Heuristique : max des tables (projection de l'état sur le sous-ensemble).
    let h = |pos: &[u32]| -> u32 {
        let mut best = 0u32;
        for t in tables.iter() {
            let mut packed = 0u32;
            for (j, &i) in t.subset.iter().enumerate() {
                packed += pos[i] * t.strides[j] as u32;
            }
            let d = t.dist[packed as usize];
            if d == u16::MAX {
                return u32::MAX / 2; // sous-ensemble irresolvable : état impossible
            }
            best = best.max(d as u32);
        }
        best
    };

    let mut pos = vec![0u32; n];
    let mut child = vec![0u32; n];
    for i in 0..n {
        pos[i] = ((start / strides[i]) % sizes[i]) as u32;
        child[i] = pos[i];
    }
    let h0 = h(&pos);

    // File : (f, g décroissant à f égal, état) ; h consistante ⇒ optimal.
    let mut open = std::collections::BinaryHeap::new();
    let mut gscore: std::collections::HashMap<u64, u32> = std::collections::HashMap::new();
    let mut parent: std::collections::HashMap<u64, (u64, u8)> = std::collections::HashMap::new();
    open.push(std::cmp::Reverse((h0, 0u32, start)));
    gscore.insert(start, 0);

    while let Some(std::cmp::Reverse((_, g, state))) = open.pop() {
        if g > gscore.get(&state).copied().unwrap_or(u32::MAX) {
            continue; // entrée périmée
        }
        if state == goal {
            // Reconstruction du mot.
            let letters = ['U', 'D', 'L', 'R'];
            let mut word = Vec::new();
            let mut cur = state;
            while cur != start {
                let (p, c) = parent[&cur];
                word.push(letters[c as usize]);
                cur = p;
            }
            word.reverse();
            return (g as u64, word);
        }
        for i in 0..n {
            pos[i] = ((state / strides[i]) % sizes[i]) as u32;
        }
        for c in 0..4 {
            let mut ns = state;
            for i in 0..n {
                let np = groups[i].nbr[pos[i] as usize][c];
                if np != NO_TILE {
                    // Le robot avance ; sinon il reste sur place.
                    child[i] = np as u32;
                    ns = ns.wrapping_add(
                        (np as u64).wrapping_sub(pos[i] as u64).wrapping_mul(strides[i]),
                    );
                } else {
                    child[i] = pos[i];
                }
            }
            let hc = h(&child);
            if hc >= u32::MAX / 2 {
                continue; // état impossible
            }
            let ng = g + 1;
            if ng < gscore.get(&ns).copied().unwrap_or(u32::MAX) {
                gscore.insert(ns, ng);
                parent.insert(ns, (state, c as u8));
                open.push(std::cmp::Reverse((ng + hc, ng, ns)));
            }
        }
    }
    panic!("aucun mot ne met tous les robots à l'abri");
}

/// Minimum d'instructions d'une région en mode diffusion.
fn broadcast_min(groups: &[Group]) -> u64 {
    let n = groups.len();
    let (_, space) = pack_strides(groups);
    if space <= 40_000_000 {
        // Espace produit modeste : BFS exact direct.
        return solve_bfs(groups);
    }
    // Espace énorme : A* + motifs (quadruplets ; ils dominent les
    // sous-ensembles plus petits).
    let pattern = n.min(4);
    let (min, word) = solve_astar(groups, pattern);
    // Vérification indépendante du mot trouvé.
    assert!(simulate(groups, &word), "mot invalide trouvé");
    assert_eq!(word.len() as u64, min);
    min
}

/// Partie 2 — produit, sur toutes les régions, du minimum d'instructions en
/// mode diffusion : un seul mot pour tous les robots de la région.
fn part2(data: &str) -> u64 {
    let mut product = 1u64;
    for region in parse_regions(data) {
        product *= broadcast_min(&groups(&region));
    }
    product
}

#[cfg(test)]
mod tests {
    use super::*;

    // Exemple de l'énoncé : trois régions (minimums 28, 36 et 48).
    const EXAMPLE: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
";

    #[test]
    fn example_regions() {
        let regions = parse_regions(EXAMPLE);
        let mins: Vec<i64> = regions.iter().map(|r| region_min(r)).collect();
        assert_eq!(mins, vec![28, 36, 48]);
    }

    #[test]
    fn example_product() {
        assert_eq!(part1(EXAMPLE), 48384);
    }

    #[test]
    fn example_broadcast_regions() {
        // Minima en mode diffusion de l'exemple : 21, 16 et 34.
        let mins: Vec<u64> = parse_regions(EXAMPLE)
            .iter()
            .map(|r| broadcast_min(&groups(r)))
            .collect();
        assert_eq!(mins, vec![21, 16, 34]);
    }

    #[test]
    fn example_broadcast_product() {
        assert_eq!(part2(EXAMPLE), 11424);
    }

    #[test]
    fn simulate_matches_puzzle_words() {
        // Mots solutions de l'énoncé (vérifiés à la main) : chaque mot doit
        // amenés tous les robots de sa région sur un abri.
        let regions = parse_regions(EXAMPLE);
        let words = [
            "RRRRDLLLLDDDDRRUURRDD",
            "DDRRRRDDLLDRDRRR",
            "RRRLDLLDDDDRRDDRRRRUULLLUURRRRDDDD",
        ];
        for (region, word) in regions.iter().zip(words.iter()) {
            let gs = groups(region);
            let letters: Vec<char> = word.chars().collect();
            assert!(simulate(&gs, &letters), "le mot de l'énoncé doit fonctionner : {word}");
            assert_eq!(word.len() as u64, broadcast_min(&gs));
        }
    }
}

pub fn run() {
    let data = common::read_input(2026, 10);

    common::report(10, 1, "instructions", part1(&data));
    common::report(10, 2, "instructions", part2(&data));
}