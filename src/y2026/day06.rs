use crate::common;

/// Parse une ligne de la forme `6-9,8` :
/// - `6` (avant le `-`) : le nœud source
/// - `9,8` (après le `-`, séparés par `,`) : ses voisins
fn parse_line(line: &str) -> (usize, Vec<usize>) {
    let (node, neighbors) = line.split_once('-').expect("expected '-'");
    let node: usize = node.parse().expect("invalid node");
    let neighbors: Vec<usize> = neighbors
        .split(',')
        .map(|s| s.parse().expect("invalid neighbor"))
        .collect();
    (node, neighbors)
}

/// Construit la grille et renvoie `grid[r * n + c] = ID` ainsi que `n` (taille).
fn build_grid(data: &str) -> (Vec<usize>, usize) {
    // 1. Adjacence non dirigée
    let connections: Vec<(usize, Vec<usize>)> = data
        .lines()
        .filter(|l| !l.is_empty())
        .map(parse_line)
        .collect();

    let max_id = connections
        .iter()
        .flat_map(|(n, nbrs)| std::iter::once(*n).chain(nbrs.iter().copied()))
        .max()
        .unwrap()
        + 1;

    let mut adj: Vec<Vec<usize>> = vec![vec![]; max_id];
    for (node, neighbors) in &connections {
        for &n in neighbors {
            adj[*node].push(n);
            adj[n].push(*node);
        }
    }

    // Nombre de lumières = taille de la grille au carré
    let n_nodes = adj.iter().filter(|a| !a.is_empty()).count();
    let n = (n_nodes as f64).sqrt() as usize;

    // 2. Coin = nœud de degré 2
    let corner = adj.iter().position(|a| a.len() == 2).expect("no corner found");

    // grid[r * n + c] = ID de la lumière à la position (r, c)
    let mut grid: Vec<Option<usize>> = vec![None; n * n];
    let mut placed: Vec<bool> = vec![false; max_id];

    // Placer le coin et ses deux voisins
    grid[0] = Some(corner);
    placed[corner] = true;
    let a = adj[corner][0];
    let b = adj[corner][1];
    grid[1] = Some(a); // (0, 1)
    placed[a] = true;
    grid[n] = Some(b); // (1, 0)
    placed[b] = true;

    // 3. Remplir la grille
    for r in 0..n {
        for c in 0..n {
            let idx = r * n + c;
            if grid[idx].is_some() {
                continue;
            }

            let above = if r > 0 { grid[(r - 1) * n + c] } else { None };
            let left = if c > 0 { grid[r * n + (c - 1)] } else { None };

            let candidate = match (above, left) {
                // Intérieur : connecté au dessus ET à gauche
                (Some(up), Some(lft)) => (0..max_id)
                    .find(|&node| {
                        !placed[node]
                            && adj[node].contains(&up)
                            && adj[node].contains(&lft)
                    })
                    .expect("interior cell not found"),
                // Bord : voisin non placé de degré ≤ 3
                (Some(ref_node), None) | (None, Some(ref_node)) => adj[ref_node]
                    .iter()
                    .copied()
                    .find(|&node| !placed[node] && adj[node].len() <= 3)
                    .or_else(|| {
                        adj[ref_node]
                            .iter()
                            .copied()
                            .find(|&node| !placed[node])
                    })
                    .expect("edge cell not found"),
                (None, None) => unreachable!(),
            };

            grid[idx] = Some(candidate);
            placed[candidate] = true;
        }
    }

    (grid.into_iter().map(|v| v.unwrap()).collect(), n)
}

/// Part 1 : trouver l'ID de la lumière au centre de la grille carrée.
fn part1(data: &str) -> i64 {
    let (grid, n) = build_grid(data);
    let center = n / 2;
    grid[center * n + center] as i64
}

/// Part 2 : coordonnées réelles de la lumière ID 2026.
///
/// La grille reconstruite (part 1) nous dit qui est à côté de qui, mais pas
/// où la grille se trouve dans le "vrai" plan. Les 3 indices de l'énoncé
/// (coordonnées réelles des lumières 1, 2, 3) permettent de recalibrer.
///
/// **Modèle :**
/// ```text
/// position_réelle = origine + nb_lignes × décalage_ligne + nb_colonnes × décalage_colonne
/// ```
/// - `origine` : le point réel du coin (row=0, col=0) de la grille
/// - `décalage_ligne` : le vecteur réel quand on avance d'une ligne
/// - `décalage_colonne` : le vecteur réel quand on avance d'une colonne
///
/// 6 inconnues (3 pour x, 3 pour y), 6 équations (3 points × 2 coords).
///
/// ---
///
/// ### Illustration
///
/// Grille 3×3 :
/// ```text
///         col 0   col 1   col 2
/// row 0: [  1,     4,     7   ]
/// row 1: [  2,     5,     8   ]
/// row 2: [  3,     6,     9   ]
/// ```
///
/// Indices : lumière 1 = (10,20), lumière 2 = (13,22), lumière 3 = (11,24)
///
/// **Étape 1 — Origine :**
/// Lumière 1 est en (row=0, col=0) → c'est le coin de la grille.
/// ```text
/// origine = (10, 20)
/// ```
///
/// **Étape 2 — Décalages :**
/// Lumière 2 est en (row=0, col=1) → 1 colonne à droite de la lumière 1.
/// ```text
/// décalage_colonne = lum2 - lum1 = (13-10, 22-20) = (3, 2)
/// ```
/// Lumière 3 est en (row=1, col=0) → 1 ligne en bas de la lumière 1.
/// ```text
/// décalage_ligne = lum3 - lum1 = (11-10, 24-20) = (1, 4)
/// ```
///
/// **Étape 3 — Position de la lumière 9** (row=2, col=2) :
/// ```text
/// position = origine + 2 × décalage_ligne + 2 × décalage_colonne
///          = (10, 20) + 2×(1, 4) + 2×(3, 2)
///          = (10, 20) + (2, 8) + (6, 4)
///          = (18, 32)
/// ```
///
/// **Visuel :**
/// ```text
/// réel y
///   ↑
///   |            · (18,32) ← lumière 9
///   |           /
///   |          /   +1 col = (3,2)
///   |         /
///   |        · (13,22) ← lumière 2
///   |        /
///   |       /    +1 ligne = (1,4)
///   |      /
///   |     · (11,24) ← lumière 3
///   |    /
///   |   · (10,20) ← lumière 1 = origine
///   +──────────────────→ réel x
/// ```
///
/// **Quand c'est pas aussi simple :** si les 3 lumières indices ne sont pas
/// "à 1 pas" du coin (ex : lumière 1 en row=2, col=3), on ne peut pas faire
/// la soustraction directe. On résout alors le système 3×3 par élimination
/// de Gauss :
/// ```text
/// origine_x + row1 × décalage_ligne_x + col1 × décalage_colonne_x = réel1_x
/// origine_x + row2 × décalage_ligne_x + col2 × décalage_colonne_x = réel2_x
/// origine_x + row3 × décalage_ligne_x + col3 × décalage_colonne_x = réel3_x
/// ```
/// (idem pour y). C'est ce que fait le code ci-dessous.
fn part2(data: &str) -> (i64, i64) {
    let (grid, n) = build_grid(data);

    // Positions dans la grille des lumières 1, 2, 3 et 2026
    let find_pos = |id: usize| -> (usize, usize) {
        for idx in 0..grid.len() {
            if grid[idx] == id {
                return (idx / n, idx % n);
            }
        }
        panic!("light {id} not found");
    };

    let (r1, c1) = find_pos(1);
    let (r2, c2) = find_pos(2);
    let (r3, c3) = find_pos(3);
    let (rt, ct) = find_pos(2026);

    // Coordonnées réelles données par l'énoncé
    let indices = [
        ((r1, c1), (47, 30)),
        ((r2, c2), (29, 59)),
        ((r3, c3), (56, 35)),
    ];

    affine_to_real(&indices, (rt, ct))
}

/// Résout un système 3×3 par élimination de Gauss.
/// `rows` : 3 équations de la forme `1*orig + row*dec_ligne + col*dec_col = reel`
/// Renvoie [origine, decalage_ligne, decalage_colonne].
fn solve3(rows: &[(f64, f64, f64)]) -> [f64; 3] {
    let mut mat = vec![
        vec![1.0, rows[0].0, rows[0].1, rows[0].2],
        vec![1.0, rows[1].0, rows[1].1, rows[1].2],
        vec![1.0, rows[2].0, rows[2].1, rows[2].2],
    ];
    for col in 0..3 {
        let mut max_row = col;
        for row in (col + 1)..3 {
            if mat[row][col].abs() > mat[max_row][col].abs() { max_row = row; }
        }
        mat.swap(col, max_row);
        let div = mat[col][col];
        for j in col..=3 { mat[col][j] /= div; }
        for row in 0..3 {
            if row == col { continue; }
            let f = mat[row][col];
            for j in col..=3 { mat[row][j] -= f * mat[col][j]; }
        }
    }
    [mat[0][3], mat[1][3], mat[2][3]]
}

/// Calcule la position réelle d'un point de la grille à partir de 3 indices.
///
/// `indices` : 3 paires ((row, col), (real_x, real_y))
/// `target`  : la position grille (row, col) à convertir
fn affine_to_real(indices: &[((usize, usize), (i64, i64))], target: (usize, usize)) -> (i64, i64) {
    let rows_x = [
        (indices[0].0 .0 as f64, indices[0].0 .1 as f64, indices[0].1 .0 as f64),
        (indices[1].0 .0 as f64, indices[1].0 .1 as f64, indices[1].1 .0 as f64),
        (indices[2].0 .0 as f64, indices[2].0 .1 as f64, indices[2].1 .0 as f64),
    ];
    let rows_y = [
        (indices[0].0 .0 as f64, indices[0].0 .1 as f64, indices[0].1 .1 as f64),
        (indices[1].0 .0 as f64, indices[1].0 .1 as f64, indices[1].1 .1 as f64),
        (indices[2].0 .0 as f64, indices[2].0 .1 as f64, indices[2].1 .1 as f64),
    ];

    let [ox, rl_x, rc_x] = solve3(&rows_x);
    let [oy, rl_y, rc_y] = solve3(&rows_y);

    let (tr, tc) = target;
    let tx = (ox + tr as f64 * rl_x + tc as f64 * rc_x).round() as i64;
    let ty = (oy + tr as f64 * rl_y + tc as f64 * rc_y).round() as i64;
    (tx, ty)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        let data = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";
        assert_eq!(part1(data), 6);
    }

    #[test]
    fn affine_simple() {
        // L'exemple illustré dans le doc comment :
        // origine = (10,20), décalage_ligne = (1,4), décalage_colonne = (3,2)
        // Lumière 1 en (0,0) → (10,20)
        // Lumière 2 en (0,1) → (13,22)
        // Lumière 3 en (1,0) → (11,24)
        let indices = [
            ((0, 0), (10, 20)),
            ((0, 1), (13, 22)),
            ((1, 0), (11, 24)),
        ];
        // Cible en (2,2) → (10,20) + 2×(1,4) + 2×(3,2) = (18,32)
        assert_eq!(affine_to_real(&indices, (2, 2)), (18, 32));
        // Cible en (0,0) → retourne l'origine
        assert_eq!(affine_to_real(&indices, (0, 0)), (10, 20));
        // Cible en (1,1) → (10,20) + (1,4) + (3,2) = (14,26)
        assert_eq!(affine_to_real(&indices, (1, 1)), (14, 26));
    }

    #[test]
    fn affine_origin_not_at_zero() {
        // Les 3 indices ne sont pas "à côté" du coin :
        // Lumière A en (2,3) → (50, 60)
        // Lumière B en (0,1) → (44, 52)
        // Lumière C en (4,0) → (46, 68)
        //
        // Solution : origine=(42,52), décalage_ligne=(1,4), décalage_colonne=(2,0)
        // Vérif : (2,3) → (42,52)+2×(1,4)+3×(2,0) = (42+2+6, 52+8+0) = (50,60) ✓
        //         (0,1) → (42,52)+0×(1,4)+1×(2,0) = (44,52) ✓
        //         (4,0) → (42,52)+4×(1,4)+0×(2,0) = (46,68) ✓
        //
        // Cible en (1,2) → (42,52) + 1×(1,4) + 2×(2,0) = (47, 56)
        let indices = [
            ((2, 3), (50, 60)),
            ((0, 1), (44, 52)),
            ((4, 0), (46, 68)),
        ];
        assert_eq!(affine_to_real(&indices, (1, 2)), (47, 56));
        // Vérifions aussi les points indices eux-mêmes :
        assert_eq!(affine_to_real(&indices, (2, 3)), (50, 60));
        assert_eq!(affine_to_real(&indices, (0, 1)), (44, 52));
        assert_eq!(affine_to_real(&indices, (4, 0)), (46, 68));
    }

    #[test]
    fn solve3_basic() {
        // x + 0y + 0z = 5  → x = 5
        // x + 0y + 1z = 8  → z = 3
        // x + 1y + 0z = 7  → y = 2
        let rows = [(0.0, 0.0, 5.0), (0.0, 1.0, 8.0), (1.0, 0.0, 7.0)];
        let [a, b, c] = solve3(&rows);
        assert!((a - 5.0).abs() < 1e-9);
        assert!((b - 2.0).abs() < 1e-9);
        assert!((c - 3.0).abs() < 1e-9);
    }
}

pub fn run() {
    let data = common::read_input(2026, 6);

    let answer = part1(&data);
    common::report(6, 1, "center light ID", answer);

    let (r, c) = part2(&data);
    common::report(6, 2, "light 2026 at", format!("{},{}", r, c));
}
