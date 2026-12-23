use crate::common;

/// Directions : UP, DOWN, LEFT, RIGHT.
const UP: usize = 0;
const DOWN: usize = 1;
const LEFT: usize = 2;
const RIGHT: usize = 3;

/// Décalages (ligne, colonne) des 4 directions, dans l'ordre
/// [UP, DOWN, LEFT, RIGHT].
const DIRS: [(i32, i32); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

/// La direction opposée (UP <-> DOWN, LEFT <-> RIGHT).
fn opposite(d: usize) -> usize {
    match d {
        UP => DOWN,
        DOWN => UP,
        LEFT => RIGHT,
        RIGHT => LEFT,
        _ => unreachable!(),
    }
}

/// Les directions vers lesquelles une forme de trace connue se connecte,
/// du point de vue de la tuile elle-même.
fn connections(shape: char) -> [bool; 4] {
    match shape {
        '|' => [true, true, false, false], //-dessus + dessous
        '-' => [false, false, true, true], //  gauche + droite
        'F' => [false, true, false, true], //  dessous + droite
        '7' => [false, true, true, false], //  dessous + gauche
        'L' => [true, false, false, true], //-dessus + droite
        'J' => [true, false, true, false], //-dessus + gauche
        _ => panic!("forme inconnue : {shape}"),
    }
}

/// La forme de trace qui relie exactement les deux directions a et b.
fn shape_from(a: usize, b: usize) -> char {
    let (lo, hi) = (a.min(b), a.max(b));
    match (lo, hi) {
        (UP, DOWN) => '|',
        (LEFT, RIGHT) => '-',
        (DOWN, RIGHT) => 'F',
        (DOWN, LEFT) => '7',
        (UP, RIGHT) => 'L',
        (UP, LEFT) => 'J',
        _ => panic!("paire de directions invalide"),
    }
}

/// Déduit la forme des traces endommagées (`.`) par propagation locale,
/// en répétant des passes jusqu'à ne plus rien pouvoir déduire.
///
/// Deux règles, appliquées à chaque tuile `.` :
///
/// 1. **Forcé par impossibilité** — une direction est *bloquée* si elle
///    donne sur le bord de la carte, sur un `#`, ou sur une trace connue
///    qui ne se connecte pas vers nous. Si exactement 2 directions sont
///    bloquées, les 2 autres sont forcées.
///
/// 2. **Forcé par connexions** — si 2 traces connexes se connectent déjà
///    vers la tuile, ce sont ses 2 connexions (une trace se connecte en
///    exactement 2 directions).
fn deduce(grid: &mut Vec<Vec<char>>) {
    let rows = grid.len();
    let cols = grid[0].len();

    loop {
        let mut changed = false;

        for r in 0..rows {
            for c in 0..cols {
                if grid[r][c] != '.' {
                    continue;
                }

                let mut blocked = [false; 4];
                let mut connected = [false; 4];

                for d in 0..4 {
                    let nr = r as i32 + DIRS[d].0;
                    let nc = c as i32 + DIRS[d].1;

                    if nr < 0 || nr >= rows as i32 || nc < 0 || nc >= cols as i32 {
                        blocked[d] = true; // bord de la carte
                        continue;
                    }

                    match grid[nr as usize][nc as usize] {
                        '#' => blocked[d] = true,
                        '.' => {} // inconnue : ni bloquée ni connectée
                        n => {
                            // Trace connue : se connecte-t-elle vers nous ?
                            if connections(n)[opposite(d)] {
                                connected[d] = true;
                            } else {
                                blocked[d] = true;
                            }
                        }
                    }
                }

                let n_blocked = blocked.iter().filter(|b| **b).count();
                let n_connected = connected.iter().filter(|c| **c).count();

                let deduced = if n_blocked == 2 {
                    // Règle 1 : les 2 directions libres sont forcées.
                    let free: Vec<usize> = (0..4).filter(|d| !blocked[*d]).collect();
                    Some(shape_from(free[0], free[1]))
                } else if n_connected == 2 {
                    // Règle 2 : les 2 connexions sont forcées.
                    let conn: Vec<usize> = (0..4).filter(|d| connected[*d]).collect();
                    Some(shape_from(conn[0], conn[1]))
                } else {
                    None
                };

                if let Some(s) = deduced {
                    grid[r][c] = s;
                    changed = true;
                }
            }
        }

        if !changed {
            break; // point fixe atteint
        }
    }
}

/// Temps d'impression de base d'une forme de trace (microsecondes).
fn base_time(shape: char) -> u64 {
    match shape {
        '|' => 2,
        '-' => 3,
        'F' => 5,
        '7' => 7,
        'L' => 11,
        'J' => 13,
        _ => 0, // obstruction ou trace non déduite
    }
}

/// Temps d'impression total d'une grille : somme, pour chaque trace, de son
/// temps de base multiplié par son facteur de position (1 + r + 1000·c).
/// Les `#` et les `.` non déduits (temps de base 0) sont ignorés.
fn score(grid: &[Vec<char>]) -> u64 {
    let mut total = 0;
    for (r, row) in grid.iter().enumerate() {
        for (c, &tile) in row.iter().enumerate() {
            let base = base_time(tile);
            if base > 0 {
                // Facteur de position : 1 + r (tuiles depuis le haut)
                // + 1000·c (tuiles depuis la gauche).
                total += base * (1 + r as u64 + 1000 * c as u64);
            }
        }
    }
    total
}

/// Partie 1 — temps d'impression total d'une carte réparée partiellement :
/// somme, pour chaque trace connue ou déduite, de son temps de base multiplié
/// par son facteur de position (1 + r + 1000·c).
fn part1(data: &str) -> u64 {
    let mut grid = common::parse_grid(data);
    deduce(&mut grid);
    score(&grid)
}

// ---------------------------------------------------------------------------
// Partie 2 — chaque trace endommagée doit être réparée de sorte que TOUTES
// les traces forment une unique boucle fermée. C'est un problème de
// satisfaction de contraintes : on résout les tuiles ambigües par
// propagation + retour sur trace, avec deux aides :
//
// - **Proposition mutuelle** — une arête existe dans la boucle dans les deux
//   sens : si la tuile A se connecte vers son voisin B, alors B se connecte
//   vers A, et réciproquement. Chaque tuile `.` garde donc un ensemble de
//   *formes candidates* (masque de 6 bits) que les voisines restreignent.
// - **Élagage** — on refuse une branche dès que les tuiles déjà résolues
//   referment une boucle alors que d'autres tuiles restent ambigües, et on
//   choisit toujours la tuile au moins de candidates (MRV).
// ---------------------------------------------------------------------------

/// Les 6 formes de trace, dans l'ordre des bits du masque de candidates.
const SHAPES: [char; 6] = ['|', '-', 'F', '7', 'L', 'J'];

/// Masque des directions utilisées par chaque forme (bit UP, DOWN, LEFT,
/// RIGHT) : `|`=dessus+dessous, `-`=gauche+droite, `F`=dessous+droite,
/// `7`=dessous+gauche, `L`=dessus+droite, `J`=dessus+gauche.
const SHAPE_DIR_MASK: [u8; 6] = [0b0011, 0b1100, 0b1010, 0b0110, 0b1001, 0b0101];

/// Index de la forme correspondant au caractère donné.
fn shape_index(c: char) -> usize {
    SHAPES
        .iter()
        .position(|&s| s == c)
        .unwrap_or_else(|| panic!("forme inconnue : {c}"))
}

/// Solveur de réparation : pour chaque tuile `.`, ensemble des formes
/// candidates (masque de bits) ; les tuiles fixes (`#` et traces connues ou
/// déduites) ne sont pas candidates mais servent de contraintes.
#[derive(Clone)]
struct Repair<'a> {
    grid: &'a [Vec<char>],
    cand: Vec<u8>,
    rows: usize,
    cols: usize,
}

impl<'a> Repair<'a> {
    fn new(grid: &'a [Vec<char>]) -> Self {
        let rows = grid.len();
        let cols = grid[0].len();
        Self {
            grid,
            cand: vec![0b111111; rows * cols],
            rows,
            cols,
        }
    }

    /// Initialise les candidates de chaque tuile `.` :
    /// - élimine les formes qui utiliseraient une direction donnant hors de
    ///   la carte ou sur un `#` ;
    /// - applique la proposition mutuelle aux voisins *fixes* : une trace
    ///   fixe se connecte vers nous ⟺ on doit se connecter vers elle.
    fn init(&mut self) -> bool {
        // Masque des formes utilisant la direction d.
        let mut using = [0u8; 4];
        for s in 0..6 {
            for d in 0..4 {
                if SHAPE_DIR_MASK[s] >> d & 1 != 0 {
                    using[d] |= 1 << s;
                }
            }
        }

        for r in 0..self.rows {
            for c in 0..self.cols {
                if self.grid[r][c] != '.' {
                    continue;
                }
                let mut mask = 0b111111;
                for d in 0..4 {
                    let nr = r as i32 + DIRS[d].0;
                    let nc = c as i32 + DIRS[d].1;
                    if nr < 0 || nr >= self.rows as i32 || nc < 0 || nc >= self.cols as i32 {
                        mask &= !using[d]; // bord de la carte
                        continue;
                    }
                    match self.grid[nr as usize][nc as usize] {
                        '#' => mask &= !using[d], // obstruction
                        '.' => {}                 // inconnue : pas de contrainte
                        n => {
                            // Proposition mutuelle : le voisin se connecte-t-il
                            // vers nous ? Si oui, notre forme doit l'utiliser.
                            let bit = if connections(n)[opposite(d)] {
                                using[d]
                            } else {
                                !using[d]
                            };
                            mask &= bit;
                        }
                    }
                }
                if mask == 0 {
                    return false; // tuile sans aucune forme possible
                }
                self.cand[r * self.cols + c] = mask;
            }
        }
        true
    }

    /// Restreint les candidates de la tuile (r, c) aux formes qui utilisent
    /// la direction `d` (`keep = true`) ou pas (`keep = false`).
    /// `false` si l'ensemble devient vide (contradiction).
    fn filter(&mut self, r: usize, c: usize, d: usize, keep: bool, work: &mut Vec<usize>) -> bool {
        let i = r * self.cols + c;
        let dir_bit = 1u8 << d;
        let mut m = self.cand[i];
        let mut new = 0u8;
        while m != 0 {
            let s = m.trailing_zeros() as usize;
            m &= m - 1;
            if (SHAPE_DIR_MASK[s] & dir_bit != 0) == keep {
                new |= 1 << s;
            }
        }
        if new == 0 {
            return false;
        }
        if new != self.cand[i] {
            self.cand[i] = new;
            if new.count_ones() == 1 {
                work.push(i); // devenue résolue : à re-propager
            }
        }
        true
    }

    /// Propage les contraintes tant que des tuiles sont résolues (forme
    /// unique) : une forme résolue impose à chaque voisine `.` d'utiliser
    /// (ou non) la direction opposée. `false` en cas de contradiction.
    fn propagate(&mut self) -> bool {
        let mut work: Vec<usize> = (0..self.rows * self.cols)
            .filter(|&i| {
                self.grid[i / self.cols][i % self.cols] == '.' && self.cand[i].count_ones() == 1
            })
            .collect();

        while let Some(i) = work.pop() {
            let mask = self.cand[i];
            if mask == 0 {
                return false;
            }
            if mask.count_ones() != 1 {
                continue; // ambiguë : aucune contrainte à émettre
            }
            let dir_mask = SHAPE_DIR_MASK[mask.trailing_zeros() as usize];
            let (r, c) = (i / self.cols, i % self.cols);
            for d in 0..4 {
                let uses = dir_mask >> d & 1 != 0;
                let nr = r as i32 + DIRS[d].0;
                let nc = c as i32 + DIRS[d].1;
                if nr < 0 || nr >= self.rows as i32 || nc < 0 || nc >= self.cols as i32 {
                    continue; // hors carte : déjà éliminé à l'init
                }
                let (nr, nc) = (nr as usize, nc as usize);
                if self.grid[nr][nc] != '.' {
                    continue; // voisine fixe : cohérence déjà appliquée à l'init
                }
                // Proposition mutuelle : le voisin doit utiliser la direction
                // opposée exactement quand on l'utilise.
                if !self.filter(nr, nc, opposite(d), uses, &mut work) {
                    return false;
                }
            }
        }
        true
    }

    /// La tuile est-« résolue » (trace fixe ou `.` à forme unique) ?
    fn resolved(&self, r: usize, c: usize) -> bool {
        match self.grid[r][c] {
            '#' => false,
            '.' => self.cand[r * self.cols + c].count_ones() == 1,
            _ => true,
        }
    }

    /// Détection de cycle prématuré (union-find) : si les tuiles résolues
    /// referment déjà une boucle alors que des `.` restent ambigües, cette
    /// branche ne peut plus former la boucle unique → impasse.
    fn has_premature_cycle(&self) -> bool {
        let mut parent: Vec<usize> = (0..self.rows * self.cols).collect();
        fn find(parent: &mut Vec<usize>, x: usize) -> usize {
            if parent[x] != x {
                parent[x] = find(parent, parent[x]);
            }
            parent[x]
        }

        for r in 0..self.rows {
            for c in 0..self.cols {
                if !self.resolved(r, c) {
                    continue;
                }
                let i = r * self.cols + c;
                let dir_mask = match self.grid[r][c] {
                    '.' => SHAPE_DIR_MASK[self.cand[i].trailing_zeros() as usize],
                    s => SHAPE_DIR_MASK[shape_index(s)],
                };
                for d in 0..4 {
                    // Chaque arête est comptée une seule fois : seulement
                    // depuis son extrémité haut-gauche (vers le bas ou la
                    // droite), sinon chaque arête paraîtrait « fermer un
                    // cycle » une deuxième fois.
                    if d != DOWN && d != RIGHT {
                        continue;
                    }
                    if dir_mask >> d & 1 == 0 {
                        continue;
                    }
                    let nr = r as i32 + DIRS[d].0;
                    let nc = c as i32 + DIRS[d].1;
                    if nr < 0 || nr >= self.rows as i32 || nc < 0 || nc >= self.cols as i32 {
                        continue;
                    }
                    let (nr, nc) = (nr as usize, nc as usize);
                    if !self.resolved(nr, nc) {
                        continue; // l'arête n'est pas encore posée des deux côtés
                    }
                    let j = nr * self.cols + nc;
                    let (ra, rb) = (find(&mut parent, i), find(&mut parent, j));
                    if ra == rb {
                        return true; // cycle refermé trop tôt
                    }
                    parent[ra] = rb;
                }
            }
        }
        false
    }

    /// Retour sur trace : propage, élagage, puis essaie chaque forme
    /// candidate de la tuile ambiguë au moins de candidates (MRV).
    fn dfs(&mut self) -> Option<Vec<Vec<char>>> {
        if !self.propagate() {
            return None;
        }

        // Tout est-il résolu ?
        let mut best: Option<(u32, usize)> = None; // (nb de candidates, index)
        for i in 0..self.rows * self.cols {
            if self.grid[i / self.cols][i % self.cols] != '.' {
                continue;
            }
            let k = self.cand[i].count_ones();
            if k == 0 {
                return None;
            }
            if k == 1 {
                continue;
            }
            if best.is_none_or(|(bk, _)| k < bk) {
                best = Some((k, i));
            }
        }
        let Some((_, i)) = best else {
            // Toutes les tuiles sont résolues : vérifie la boucle unique.
            return self.check_loop();
        };

        if self.has_premature_cycle() {
            return None;
        }

        // Essaie chaque candidate de la tuile la plus contrainte.
        let mut m = self.cand[i];
        while m != 0 {
            let s = m.trailing_zeros() as usize;
            m &= m - 1;
            let mut copy = self.clone();
            copy.cand[i] = 1 << s;
            if let Some(sol) = copy.dfs() {
                return Some(sol);
            }
        }
        None
    }

    /// Vérifie que les traces forment une unique boucle fermée couvrant
    /// toutes les tuiles non obstructives, et renvoie la grille complète.
    fn check_loop(&self) -> Option<Vec<Vec<char>>> {
        let mut full = self.grid.to_vec();
        let mut total = 0usize;
        let mut start = None;
        for r in 0..self.rows {
            for c in 0..self.cols {
                if full[r][c] == '#' {
                    continue;
                }
                total += 1;
                if full[r][c] == '.' {
                    full[r][c] = SHAPES[self.cand[r * self.cols + c].trailing_zeros() as usize];
                }
                if start.is_none() {
                    start = Some((r, c));
                }
            }
        }

        // Parcours de la boucle : deterministic (chaque tuile a exactement
        // 2 connexions, on sort par celle qu'on n'a pas empruntée pour
        // arriver). Succès ⟺ on revient au départ après `total` tuiles.
        let (sr, sc) = start?;
        let (mut r, mut c) = (sr, sc);
        let mut prev: Option<usize> = None; // direction du déplacement précédent
        let mut visited = 0;
        loop {
            visited += 1;
            if visited > total {
                return None;
            }
            let dir_mask = SHAPE_DIR_MASK[shape_index(full[r][c])];
            let exit = (0..4).find(|&d| {
                dir_mask >> d & 1 != 0 && prev.is_none_or(|p| d != opposite(p))
            })?;
            let nr = r as i32 + DIRS[exit].0;
            let nc = c as i32 + DIRS[exit].1;
            if nr < 0 || nr >= self.rows as i32 || nc < 0 || nc >= self.cols as i32 {
                return None;
            }
            let (nr, nc) = (nr as usize, nc as usize);
            if full[nr][nc] == '#' {
                return None;
            }
            if nr == sr && nc == sc {
                // Boucle fermée : valide seulement si elle est géante.
                return (visited == total).then_some(full);
            }
            prev = Some(exit);
            r = nr;
            c = nc;
        }
    }

    /// Répare la carte : `Some(grille complète)` si les traces forment une
    /// unique boucle fermée, `None` sinon.
    fn repair(mut self) -> Option<Vec<Vec<char>>> {
        if !self.init() {
            return None;
        }
        self.dfs()
    }
}

/// Répare complètement la carte (partie 2) : déduit d'abord les formes
/// locales (partie 1), puis complète par recherche jusqu'à la boucle unique.
fn repair_full(data: &str) -> Option<Vec<Vec<char>>> {
    let mut grid = common::parse_grid(data);
    deduce(&mut grid);
    Repair::new(&grid).repair()
}

/// Partie 2 — temps d'impression de la carte entièrement réparée : toutes
/// les traces forment une unique boucle fermée.
fn part2(data: &str) -> u64 {
    score(&repair_full(data).expect("aucune boucle unique ne répare cette carte"))
}

#[cfg(test)]
mod tests {
    use super::*;

    // Exemple 1 de l'énoncé : la grille déduite est donnée caractères
    // près, ce qui permet de vérifier la propagation exactement.
    const EXAMPLE1: &str = "\
...#..
......
F...F.
L..7..
......
...#..
";

    const EXAMPLE1_DEDUICED: &str = "\
F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ
";

    // Petit exemple : aucune trace endommagée.
    const EXAMPLE2: &str = "\
F-7
|#|
L-J
";

    // Exemple 3 de l'énoncé : grille 10×10 avec grille déduite fournie.
    const EXAMPLE3: &str = "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
";

    const EXAMPLE3_DEDUICED: &str = "\
F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J
";

    #[test]
    fn example1_deduced_grid() {
        let mut grid = common::parse_grid(EXAMPLE1);
        deduce(&mut grid);
        assert_eq!(grid, common::parse_grid(EXAMPLE1_DEDUICED));
    }

    #[test]
    fn example1_total() {
        assert_eq!(part1(EXAMPLE1), 290521);
    }

    #[test]
    fn example2_total() {
        assert_eq!(part1(EXAMPLE2), 50104);
    }

    #[test]
    fn example3_deduced_grid() {
        let mut grid = common::parse_grid(EXAMPLE3);
        deduce(&mut grid);
        assert_eq!(grid, common::parse_grid(EXAMPLE3_DEDUICED));
    }

    #[test]
    fn example3_total() {
        assert_eq!(part1(EXAMPLE3), 1853455);
    }

    // --- Partie 2 ---

    // Réparation complète de l'exemple 1 (donnée dans l'énoncé).
    const EXAMPLE1_FULL: &str = "\
F-7#F7
L7|FJ|
FJLJFJ
L7F7L7
FJ|L7|
L-J#LJ
";

    // Réparation complète de l'exemple 3 (donnée dans l'énoncé).
    const EXAMPLE3_FULL: &str = "\
F7F-7F7F-7
|||FJ||L7|
||||FJL-J|
|LJLJF---J
L--7#L---7
F--JF-7F7|
|F7#L7||||
|||F7|LJLJ
|||||L---7
LJLJL----J
";

    #[test]
    fn example1_full_grid() {
        assert_eq!(
            repair_full(EXAMPLE1),
            Some(common::parse_grid(EXAMPLE1_FULL))
        );
    }

    #[test]
    fn example1_part2_total() {
        assert_eq!(part2(EXAMPLE1), 662985);
    }

    #[test]
    fn example2_part2_total() {
        // Aucune trace endommagée : la boucle existe déjà.
        assert_eq!(part2(EXAMPLE2), 50104);
    }

    #[test]
    fn example3_full_grid() {
        assert_eq!(
            repair_full(EXAMPLE3),
            Some(common::parse_grid(EXAMPLE3_FULL))
        );
    }

    #[test]
    fn example3_part2_total() {
        assert_eq!(part2(EXAMPLE3), 2663193);
    }
}

pub fn run() {
    let data = common::read_input(2026, 9);

    common::report(9, 1, "microseconds", part1(&data));
    common::report(9, 2, "microseconds", part2(&data));
}
