use crate::common;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

// ---------------------------------------------------------------------------
// Le schéma décrit des TYPES de pièces, chacun nommé par un caractère
// (sensibles à la casse). Chaque type a deux diagrammes carrés :
//
// - le MODE RÉCURSIF (premier diagramme) : une grille de noms de pièces ;
// - le MODE BANAL (deuxième diagramme) : une grille de murs `#` et de sol
//   `.`, avec UNE seule ouverture au milieu de chacune des 4 parois.
//
// L'atelier est la pièce `T` déployée en mode récursif, déployée huit fois,
// puis chaque pièce du résultat est déployée en mode banal. Sur une entrée
// réelle (pièces de 19x19), la carte finale fait 19^10 cellules de côté
// (~6 billions) : impossible de la parcourir telle quelle.
//
// CLÉ DE LA SOLUTION : chaque pièce banale a une seule porte au milieu de
// chaque paroi, donc ce qui compte d'une pièce, c'est la distance entre
// ses 4 portes : un TABLEAU 4x4 (infini si deux portes ne se rejoignent
// pas). Une pièce déployée une fois est un carré de pièces ; le schéma est
// fait pour que, sur chaque côté, SEULE la porte du milieu mène quelque
// part (les autres sont des impasses — vérifié à chaque niveau). Une pièce
// déployée est donc encore une pièce à 4 portes, et son tableau se calcule
// par une petite Dijkstra sur la grille de pièces (4 nœuds par pièce), en
// utilisant les tableaux des pièces internes. On remonte ainsi niveau par
// niveau jusqu'à l'atelier entier : la réponse est la distance porte-gauche
// → porte-droite du tableau final.
// ---------------------------------------------------------------------------

/// Nombre de déploiements récursifs (énoncé : huit), puis le dernier
/// « niveau » est le déploiement en mode banal : `EXPANSIONS + 1` niveaux.
const EXPANSIONS: usize = 8;

/// Les quatre côtés, dans l'ordre du tableau 4x4.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    Top,
    Bottom,
    Left,
    Right,
}

const SIDES: [Side; 4] = [Side::Top, Side::Bottom, Side::Left, Side::Right];

const fn idx(s: Side) -> usize {
    match s {
        Side::Top => 0,
        Side::Bottom => 1,
        Side::Left => 2,
        Side::Right => 3,
    }
}

const fn opp(s: Side) -> Side {
    match s {
        Side::Top => Side::Bottom,
        Side::Bottom => Side::Top,
        Side::Left => Side::Right,
        Side::Right => Side::Left,
    }
}

/// Pas unitaire vers l'extérieur du côté `s`.
const fn delta(s: Side) -> (isize, isize) {
    match s {
        Side::Top => (-1, 0),
        Side::Bottom => (1, 0),
        Side::Left => (0, -1),
        Side::Right => (0, 1),
    }
}

/// Un côté « horizontal » ? (la position le long du côté est alors la
/// colonne ; pour left/right c'est la ligne.)
const fn across(s: Side) -> bool {
    matches!(s, Side::Left | Side::Right)
}

/// Position (r, c) de la i-ème case le long du côté `side` d'un carré `n`.
fn edge(n: usize, side: Side, i: usize) -> (usize, usize) {
    match side {
        Side::Top => (0, i),
        Side::Bottom => (n - 1, i),
        Side::Left => (i, 0),
        Side::Right => (i, n - 1),
    }
}

/// Tableau de portes : `links[a][b]` = nombre de pas de la porte `a` à la
/// porte `b` (`None` = les deux portes ne communiquent pas).
type Table = [[Option<u64>; 4]; 4];

/// Un type de pièce : ses deux diagrammes, et le tableau de ses 4 portes
/// (au niveau courant).
struct Room {
    /// Diagramme récursif : grille de noms de pièces.
    template: Vec<Vec<u8>>,
    /// Diagramme banal : `#` murs, `.` sol. Ne sert qu'aux contre-épreuves
    /// par force brute des tests.
    #[allow(dead_code)]
    shape: Vec<Vec<u8>>,
    links: Table,
}

/// Analyse le schéma : blocs `Room "X":` suivis de deux diagrammes
/// consécutifs (le récursif, puis le banal).
fn parse(data: &str) -> HashMap<u8, Room> {
    let mut rooms: HashMap<u8, Room> = HashMap::new();
    let mut name: Option<u8> = None;
    let mut grids: Vec<Vec<String>> = Vec::new();
    let mut rows: Vec<String> = Vec::new();

    // `Room "":` factice pour fermer la dernière pièce.
    for line in data.lines().chain(std::iter::once("Room \"\":")) {
        let line = line.trim();
        if !line.is_empty() && !line.starts_with("Room ") {
            rows.push(line.to_string());
            continue;
        }
        if !rows.is_empty() {
            grids.push(std::mem::take(&mut rows));
        }
        if !line.is_empty() {
            if let Some(n) = name {
                assert_eq!(grids.len(), 2, "la pièce {n:?} doit avoir deux diagrammes");
                let (template, shape) = (&grids[0], &grids[1]);
                rooms.insert(n, make_room(n, template, shape));
            }
            // `Room "X":` → le nom est le caractère entre guillemets.
            name = Some(line.as_bytes()[6]);
            grids = Vec::new();
        }
    }
    rooms
}

/// Construit une pièce : localise les 4 portes (au milieu de chaque paroi)
/// et calcule son tableau par BFS dans le diagramme banal.
fn make_room(name: u8, template: &[String], shape: &[String]) -> Room {
    let m = shape.len();
    assert!(m % 2 == 1, "la pièce {name:?} doit avoir une taille impaire");
    let mid = m / 2;

    // Porte de chaque côté : il y en a une seule, au milieu de la paroi.
    let mut doors = [0usize; 4];
    for (si, side) in SIDES.iter().enumerate() {
        let found: Vec<usize> = (0..m)
            .filter(|&i| {
                let (r, c) = edge(m, *side, i);
                shape[r].as_bytes()[c] == b'.'
            })
            .collect();
        assert!(
            found == [mid],
            "la pièce {name:?} doit avoir une seule porte, au milieu de sa paroi {side:?}"
        );
        let (r, c) = edge(m, *side, mid);
        doors[si] = r * m + c;
    }

    // BFS depuis chaque porte.
    let mut links: Table = [[None; 4]; 4];
    for (si, &src) in doors.iter().enumerate() {
        let dist = bfs(shape, src);
        for oi in 0..4 {
            if oi == si {
                continue;
            }
            if let Some(d) = dist[doors[oi]] {
                links[si][oi] = Some(d);
            }
        }
    }

    let to_bytes = |grid: &[String]| {
        grid.iter()
            .map(|l| l.trim().as_bytes().to_vec())
            .collect()
    };
    Room {
        template: to_bytes(template),
        shape: to_bytes(shape),
        links,
    }
}

/// Distances (nombre de pas) de `src` à toutes les cases du sol.
fn bfs(shape: &[String], src: usize) -> Vec<Option<u64>> {
    let m = shape.len();
    let mut dist = vec![None; m * m];
    let mut queue: Vec<usize> = vec![src];
    dist[src] = Some(0);
    let mut head = 0;
    while head < queue.len() {
        let here = queue[head];
        head += 1;
        let (r, c) = (here / m, here % m);
        for (dr, dc) in [(-1isize, 0), (1, 0), (0, -1), (0, 1)] {
            let (nr, nc) = (r as isize + dr, c as isize + dc);
            if !(0..m as isize).contains(&nr) || !(0..m as isize).contains(&nc) {
                continue;
            }
            let there = (nr as usize) * m + nc as usize;
            if shape[nr as usize].as_bytes()[nc as usize] == b'.' && dist[there].is_none() {
                dist[there] = Some(dist[here].unwrap() + 1);
                queue.push(there);
            }
        }
    }
    dist
}

/// Identifiant d'un nœud : la porte `side` de la pièce (r, c) d'une grille
/// `g x g`.
fn node(g: usize, r: usize, c: usize, side: Side) -> u32 {
    ((r * g + c) * 4 + idx(side)) as u32
}

/// Dijkstra depuis la porte en position `i` du côté `side` d'une pièce
/// déployée (grille `g x g` de pièces internes). Renvoie les SORTIES :
/// pour chaque (côté, position), nombre de pas jusqu'à la porte de sortie.
fn explore(
    template: &[Vec<u8>],
    tables: &HashMap<u8, &Table>,
    side: Side,
    i: usize,
) -> Vec<Option<u64>> {
    let g = template.len();
    let (r0, c0) = edge(g, side, i);
    let start = node(g, r0, c0, side);

    let mut dist: Vec<Option<u64>> = vec![None; g * g * 4];
    let mut heap: BinaryHeap<(Reverse<u64>, u32)> = BinaryHeap::new();
    dist[start as usize] = Some(0);
    heap.push((Reverse(0), start));

    let mut exits: Vec<Option<u64>> = vec![None; 4 * g];
    while let Some((Reverse(d), at)) = heap.pop() {
        if dist[at as usize] != Some(d) {
            continue; // entrée obsolète de la file
        }
        let here = SIDES[(at % 4) as usize];
        let (r, c) = ((at / 4) as usize / g, (at / 4) as usize % g);
        let child = template[r][c];

        // Traversée de la pièce interne : de cette porte à ses autres
        // portes, avec les distances de son tableau.
        for (oi, &len) in tables[&child][idx(here)].iter().enumerate() {
            let Some(len) = len else { continue };
            let to = node(g, r, c, SIDES[oi]);
            if dist[to as usize].map_or(true, |x| d + len < x) {
                dist[to as usize] = Some(d + len);
                heap.push((Reverse(d + len), to));
            }
        }

        // À travers la porte : dans la pièce voisine, ou hors de la pièce
        // déployée (une sortie).
        let (dr, dc) = delta(here);
        let (nr, nc) = (r as isize + dr, c as isize + dc);
        if (0..g as isize).contains(&nr) && (0..g as isize).contains(&nc) {
            let to = node(g, nr as usize, nc as usize, opp(here));
            if dist[to as usize].map_or(true, |x| d + 1 < x) {
                dist[to as usize] = Some(d + 1);
                heap.push((Reverse(d + 1), to));
            }
        } else if at != start {
            let pos = if across(here) { r } else { c };
            let e = idx(here) * g + pos;
            exits[e] = exits[e].map_or(Some(d), |x| Some(x.min(d)));
        }
    }
    exits
}

/// Tableau de la pièce déployée à partir des tableaux de ses pièces
/// internes. Vérifie la propriété « seule la porte du milieu d'un côté
/// mène quelque part » ; si une porte excentrique donnait sur l'extérieur,
/// la pièce déployée ne serait plus une pièce à 4 portes et tout serait
/// faux — on lève la panique plutôt que de répondre n'importe quoi.
fn expand(template: &[Vec<u8>], tables: &HashMap<u8, &Table>) -> Table {
    let g = template.len();
    let mid = g / 2;
    let mut links: Table = [[None; 4]; 4];

    for side in SIDES {
        for i in 0..g {
            let exits = explore(template, tables, side, i);
            for (e, &d) in exits.iter().enumerate() {
                let Some(d) = d else { continue };
                let (o_side, j) = (SIDES[e / g], e % g);
                assert!(
                    i == mid && j == mid,
                    "la porte ({side:?}, {i}) donne sur l'extérieur par \
                     ({o_side:?}, {j}) : une pièce déployée n'est pas une \
                     pièce à quatre portes"
                );
                if i == mid {
                    links[idx(side)][idx(o_side)] = Some(d);
                }
            }
        }
    }
    links
}

/// Tableaux de toutes les pièces après `levels` niveaux (0 = pièce banale).
fn tables_after(rooms: &HashMap<u8, Room>, levels: usize) -> HashMap<u8, Table> {
    let mut tables: HashMap<u8, Table> = rooms.iter().map(|(n, r)| (*n, r.links)).collect();
    for _ in 0..levels {
        let borrowed: HashMap<u8, &Table> = tables.iter().map(|(n, t)| (*n, t)).collect();
        let mut next: HashMap<u8, Table> = HashMap::with_capacity(rooms.len());
        for (n, r) in rooms.iter() {
            next.insert(*n, expand(&r.template, &borrowed));
        }
        tables = next;
    }
    tables
}

/// Partie 1 — le plus petit nombre de pas d'un espace libre de la colonne
/// de gauche à un espace libre de la colonne de droite, dans l'atelier
/// entièrement déployé. Seules les portes centrales du milieu comptent
/// (les autres sont des impasses), donc c'est la distance porte gauche →
/// porte droite du tableau final.
fn part1(data: &str) -> u64 {
    let rooms = parse(data);
    let tables = tables_after(&rooms, EXPANSIONS + 1);
    tables[&b'T']
        [idx(Side::Left)][idx(Side::Right)]
        .expect("les portes gauche/droite de T doivent communiquer")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Schéma de l'exemple de l'énoncé (pièces de 5x5).
    const EXAMPLE: &str = "\
Room \"T\":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room \"t\":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room \"9\":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room \"2\":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##";

    /// Construit la carte cellulaire complète après `expansions`
    /// déploiements (contre-épreuve par force brute).
    fn build_map(rooms: &HashMap<u8, Room>, expansions: usize) -> Vec<Vec<u8>> {
        let g = rooms[&b'T'].template.len();
        let mut grid: Vec<Vec<u8>> = rooms[&b'T']
            .template
            .iter()
            .map(|row| row.clone())
            .collect();
        for _ in 0..expansions {
            let mut ng: Vec<Vec<u8>> = Vec::new();
            for row in &grid {
                for i in 0..g {
                    ng.push(row.iter().flat_map(|&ch| rooms[&ch].template[i].clone()).collect());
                }
            }
            grid = ng;
        }
        let mut map: Vec<Vec<u8>> = Vec::new();
        for row in &grid {
            for i in 0..g {
                map.push(
                    row.iter()
                        .flat_map(|&ch| rooms[&ch].shape[i].clone())
                        .collect(),
                );
            }
        }
        map
    }

    fn bfs_left_to_right(map: &[Vec<u8>]) -> u64 {
        let n = map.len();
        let mut dist = vec![None; n * n];
        let mut queue: Vec<usize> = Vec::new();
        for r in 0..n {
            if map[r][0] == b'.' {
                dist[r * n] = Some(0);
                queue.push(r * n);
            }
        }
        let mut best: Option<u64> = None;
        let mut head = 0;
        while head < queue.len() {
            let here = queue[head];
            head += 1;
            let (r, c) = (here / n, here % n);
            let d = dist[here].unwrap();
            if c == n - 1 {
                best = Some(best.map_or(d, |x| x.min(d)));
                continue;
            }
            for (dr, dc) in [(-1isize, 0), (1, 0), (0, -1), (0, 1)] {
                let (nr, nc) = (r as isize + dr, c as isize + dc);
                if !(0..n as isize).contains(&nr) || !(0..n as isize).contains(&nc) {
                    continue;
                }
                let there = (nr as usize) * n + nc as usize;
                if map[nr as usize][nc as usize] == b'.' && dist[there].is_none() {
                    dist[there] = Some(d + 1);
                    queue.push(there);
                }
            }
        }
        best.expect("il doit exister un chemin")
    }

    fn example_rooms() -> HashMap<u8, Room> {
        parse(EXAMPLE)
    }

    #[test]
    fn example_part1() {
        // L'énoncé : huit déploiements → 19472200 pas.
        assert_eq!(part1(EXAMPLE), 19472200);
    }

    #[test]
    fn example_matches_brute_force() {
        // Contre-épreuve indépendante : force brute sur les petits
        // déploiements (25x25 et 125x125).
        let rooms = example_rooms();
        for expansions in 0..=1 {
            let brute = bfs_left_to_right(&build_map(&rooms, expansions));
            let tables = tables_after(&rooms, expansions + 1);
            let table = tables[&b'T'][idx(Side::Left)][idx(Side::Right)].unwrap();
            assert_eq!(brute, table, "mismatch à {expansions} déploiements");
        }
    }

    #[test]
    fn parses_example_rooms() {
        let rooms = example_rooms();
        assert_eq!(rooms.len(), 4);
        assert!(rooms.contains_key(&b'T'));
        // Tableau de la pièce T banale : les portes gauche/droite sont à 6
        // pas l'une de l'autre (détour autour du mur central).
        assert_eq!(rooms[&b'T'].links[idx(Side::Left)][idx(Side::Right)], Some(6));
    }
}

pub fn run() {
    let data = common::read_input(2026, 12);

    common::report(12, 1, "steps", part1(&data));
    // Partie 2 : énoncé verrouillé tant que la partie 1 n'est pas soumise.
}
