use crate::common;
use std::collections::HashMap;

/// Définition d'une contrainte dans l'input.
#[derive(Debug)]
enum Constraint {
    /// `NAME is at x,y` — coordonnée absolue.
    At { name: String, x: i64, y: i64 },
    /// `NAME is +dx,dy from OTHER` — pos(NAME) = pos(OTHER) + (dx, dy).
    From { name: String, dx: i64, dy: i64, other: String },
    /// `NAME is between A and B` — pos(NAME) = (pos(A) + pos(B)) / 2.
    Between { name: String, a: String, b: String },
}

/// Parse une ligne d'input.
fn parse_line(line: &str) -> Constraint {
    if line.contains(" is at ") {
        let (name, rest) = line.split_once(" is at ").unwrap();
        let (x, y) = rest.split_once(',').unwrap();
        Constraint::At {
            name: name.to_string(),
            x: x.parse().unwrap(),
            y: y.parse().unwrap(),
        }
    } else if line.contains(" is between ") {
        let (name, rest) = line.split_once(" is between ").unwrap();
        let (a, b) = rest.split_once(" and ").unwrap();
        Constraint::Between {
            name: name.to_string(),
            a: a.to_string(),
            b: b.to_string(),
        }
    } else if line.contains(" from ") {
        let (name, rest) = line.split_once(" is ").unwrap();
        let (offset, other) = rest.split_once(" from ").unwrap();
        let (dx, dy) = offset.split_once(',').unwrap();
        Constraint::From {
            name: name.to_string(),
            dx: dx.parse().unwrap(),
            dy: dy.parse().unwrap(),
            other: other.to_string(),
        }
    } else {
        panic!("unrecognized line format: {line}");
    }
}

/// Résout un système linéaire sous-déterminé (m équations, n inconnues, m ≤ n)
/// par élimination de Gauss-Jordan. Renvoie une solution particulière
/// (les variables libres sont mises à 0).
///
/// La matrice est augmentée : chaque ligne est [coef_0, coef_1, ..., coef_{n-1} | rhs].
///
/// Algorithme en 4 phases :
///
/// **A. Sélection du pivot** — Pour chaque colonne, on cherche la ligne (à partir
///     de `row_idx`) qui a la plus grande valeur absolue dans cette colonne.
///     C'est la "pivotisation partielle" : elle évite de diviser par un nombre
///     très petit (instabilité numérique). Si tous les coefficients sont ~0,
///     la colonne est "libre" (pas de pivot) et on passe à la suivante.
///
/// **B. Normalisation** — On divise toute la ligne du pivot par le coefficient
///     pivot, pour le ramener à 1. La ligne devient : [0 ... 1 ... | valeur].
///
/// **C. Élimination (Gauss-Jordan)** — On soustrait un multiple de la ligne
///     pivot de TOUTES les autres lignes, pour mettre à 0 le coefficient dans
///     la colonne pivot. À la fin, chaque colonne pivot contient un 1 unique
///     et des 0 ailleurs (forme échelonnée réduite).
///
/// **D. Extraction** — Après A+B+C, la matrice est en forme échelonnée réduite.
///     Chaque ligne i dit directement : x_{col_pivot[i]} = rhs_i.
///     Les colonnes sans pivot sont les "variables libres", qu'on met à 0
///     pour obtenir une solution particulière.
///
/// ---
///
/// ### Illustration concrète (coordonnée x, 5 nœuds autour de X)
///
/// Contraintes :
/// ```text
/// A        is at 100,200                → ancrage absolu
/// CHDVH    is +10,+20 from A            → CHDVH = A + (10, 20)
/// BH       is -17,+197 from CHDVH       → BH = CHDVH + (-17, 197)
/// MRDNCR   is +5,-3 from BH             → MRDNCR = BH + (5, -3)
/// X        is between CHDVH and MRDNCR  → 2X = CHDVH + MRDNCR
/// ```
///
/// Matrice augmentée initiale (colonnes : A, CHDVH, BH, X, MRDNCR) :
/// ```text
///         A   CHDVH  BH   X  MRDNCR | rhs
/// Eq 1: [ 1,   0,    0,   0,   0   | 100 ]   A = 100
/// Eq 2: [-1,   1,    0,   0,   0   |  10 ]   CHDVH - A = 10
/// Eq 3: [ 0,  -1,    1,   0,   0   | -17 ]   BH - CHDVH = -17
/// Eq 4: [ 0,  -1,    0,   2,  -1   |   0 ]   2X - CHDVH - MRDNCR = 0
/// Eq 5: [ 0,   0,   -1,   0,   1   |   5 ]   MRDNCR - BH = 5
/// ```
///
/// **Colonne A (col 0)** — pivot ligne 0, on élimine A de la ligne 2 :
/// ```text
/// [ 1,   0,    0,   0,   0   | 100 ]  ← pivot
/// [ 0,   1,    0,   0,   0   | 110 ]  ← eq2 + eq1
/// [ 0,  -1,    1,   0,   0   | -17 ]
/// [ 0,  -1,    0,   2,  -1   |   0 ]
/// [ 0,   0,   -1,   0,   1   |   5 ]
/// ```
///
/// **Colonne CHDVH (col 1)** — pivot ligne 1, on élimine de lignes 3 et 4 :
/// ```text
/// [ 1,   0,    0,   0,    0  | 100 ]
/// [ 0,   1,    0,   0,    0  | 110 ]  ← pivot
/// [ 0,   0,    1,   0,    0  |  93 ]  ← eq3 + eq_chdvh
/// [ 0,   0,    0,   2,   -1  | 110 ]  ← eq4 + eq_chdvh
/// [ 0,   0,   -1,   0,    1  |   5 ]
/// ```
///
/// **Colonne BH (col 2)** — pivot ligne 2, on élimine de la ligne 5 :
/// ```text
/// [ 1,   0,   0,   0,   0  | 100 ]
/// [ 0,   1,   0,   0,   0  | 110 ]
/// [ 0,   0,   1,   0,   0  |  93 ]  ← pivot
/// [ 0,   0,   0,   2,  -1  | 110 ]
/// [ 0,   0,   0,   0,   1  |  98 ]  ← eq5 + eq_bh
/// ```
///
/// **Colonne X (col 3)** — pivot ligne 3, on normalise (÷2) :
/// ```text
/// [ 1,   0,   0,   0,    0   | 100 ]
/// [ 0,   1,   0,   0,    0   | 110 ]
/// [ 0,   0,   1,   0,    0   |  93 ]
/// [ 0,   0,   0,   1,  -0.5  |  55 ]  ← pivot (2÷2=1, -1÷2=-0.5, 110÷2=55)
/// [ 0,   0,   0,   0,    1   |  98 ]
/// ```
///
/// **Colonne MRDNCR (col 4)** — pivot ligne 4, on élimine dans ligne 3 :
/// ```text
/// [ 1,   0,   0,   0,   0  | 100 ]  → A = 100
/// [ 0,   1,   0,   0,   0  | 110 ]  → CHDVH = 110
/// [ 0,   0,   1,   0,   0  |  93 ]  → BH = 93
/// [ 0,   0,   0,   1,   0  | 104 ]  → X = 104  ✅  (55 + 0.5×98 = 104)
/// [ 0,   0,   0,   0,   1  |  98 ]  → MRDNCR = 98
/// ```
///
/// Chaque ligne est désormais `x_i = constante` : lecture directe du résultat.
fn solve_underdetermined(matrix: &mut Vec<Vec<f64>>) -> Option<Vec<f64>> {
    let m = matrix.len();
    let n = matrix[0].len() - 1; // dernière colonne = terme constant

    let mut row_idx = 0;
    let mut col_pivot: Vec<usize> = Vec::new(); // colonnes qui ont un pivot

    for col in 0..n {
        if row_idx >= m {
            break; // plus de lignes disponibles
        }

        // === A. Sélection du pivot ===
        // Trouver la ligne avec le plus grand |coefficient| dans cette colonne
        let mut max_row = row_idx;
        for row in (row_idx + 1)..m {
            if matrix[row][col].abs() > matrix[max_row][col].abs() {
                max_row = row;
            }
        }
        // Si le plus grand est ~0 : pas de pivot, colonne libre
        if matrix[max_row][col].abs() < 1e-10 {
            continue;
        }
        // Amener la meilleure ligne en position `row_idx`
        matrix.swap(row_idx, max_row);
        col_pivot.push(col);

        // === B. Normalisation ===
        // Diviser la ligne pivot par elle-même pour obtenir un 1
        let div = matrix[row_idx][col];
        for j in col..=n {
            matrix[row_idx][j] /= div;
        }

        // === C. Élimination des autres lignes ===
        // Pour chaque autre ligne, soustraire (coefficient × ligne_pivot)
        // pour annuler le coefficient dans la colonne `col`
        for row in 0..m {
            if row == row_idx {
                continue;
            }
            let factor = matrix[row][col];
            if factor.abs() < 1e-15 {
                continue; // déjà ~0, pas de travail
            }
            for j in col..=n {
                matrix[row][j] -= factor * matrix[row_idx][j];
            }
        }
        row_idx += 1;
    }

    // === D. Vérification de cohérence + extraction ===
    // Les lignes restantes (de row_idx à m) doivent être [0 0 ... 0 | 0].
    // Une ligne [0 0 ... 0 | b] avec b ≠ 0 signifie "0 = b" → incohérent.
    for row in row_idx..m {
        let lhs: f64 = (0..n).map(|j| matrix[row][j].abs()).sum();
        if lhs < 1e-10 && matrix[row][n].abs() > 1e-10 {
            return None; // système incohérent
        }
    }

    // Solution particulière : variables libres = 0, variables pivot = rhs
    let mut solution = vec![0.0; n];
    for (i, &col) in col_pivot.iter().enumerate() {
        solution[col] = matrix[i][n];
    }
    Some(solution)
}

/// Résout toutes les coordonnées en construisant un système d'équations linéaires.
fn resolve_all(constraints: &[Constraint]) -> HashMap<String, (i64, i64)> {
    // Indexer les nœuds
    let mut node_index: HashMap<String, usize> = HashMap::new();
    let mut nodes: Vec<String> = Vec::new();
    let register = |name: &str, node_index: &mut HashMap<String, usize>, nodes: &mut Vec<String>| -> usize {
        if let Some(&idx) = node_index.get(name) {
            idx
        } else {
            let idx = nodes.len();
            nodes.push(name.to_string());
            node_index.insert(name.to_string(), idx);
            idx
        }
    };

    for c in constraints {
        match c {
            Constraint::At { name, .. } => { register(name, &mut node_index, &mut nodes); }
            Constraint::From { name, other, .. } => { register(name, &mut node_index, &mut nodes); register(other, &mut node_index, &mut nodes); }
            Constraint::Between { name, a, b } => { register(name, &mut node_index, &mut nodes); register(a, &mut node_index, &mut nodes); register(b, &mut node_index, &mut nodes); }
        }
    }
    let n = nodes.len();

    // Construire les matrices augmentées pour x et y
    let mut mat_x: Vec<Vec<f64>> = Vec::new();
    let mut mat_y: Vec<Vec<f64>> = Vec::new();

    for c in constraints {
        let mut row_x = vec![0.0; n + 1];
        let mut row_y = vec![0.0; n + 1];

        match c {
            Constraint::At { name, x, y } => {
                let i = node_index[name];
                row_x[i] = 1.0;
                row_x[n] = *x as f64;
                row_y[i] = 1.0;
                row_y[n] = *y as f64;
            }
            Constraint::From { name, dx, dy, other } => {
                let i = node_index[name];
                let j = node_index[other];
                // x_i - x_j = dx
                row_x[i] = 1.0;
                row_x[j] = -1.0;
                row_x[n] = *dx as f64;
                row_y[i] = 1.0;
                row_y[j] = -1.0;
                row_y[n] = *dy as f64;
            }
            Constraint::Between { name, a, b } => {
                let i = node_index[name];
                let ia = node_index[a];
                let ib = node_index[b];
                // 2*x_i - x_a - x_b = 0
                row_x[i] = 2.0;
                row_x[ia] = -1.0;
                row_x[ib] = -1.0;
                row_x[n] = 0.0;
                row_y[i] = 2.0;
                row_y[ia] = -1.0;
                row_y[ib] = -1.0;
                row_y[n] = 0.0;
            }
        }
        mat_x.push(row_x);
        mat_y.push(row_y);
    }

    let sol_x = solve_underdetermined(&mut mat_x).expect("système x incohérent");
    let sol_y = solve_underdetermined(&mut mat_y).expect("système y incohérent");

    let mut result = HashMap::new();
    for (i, name) in nodes.iter().enumerate() {
        let x = sol_x[i].round() as i64;
        let y = sol_y[i].round() as i64;
        result.insert(name.clone(), (x, y));
    }
    result
}

/// Part 1 : coordonnées du nœud SHOVEL.
fn part1(data: &str) -> (i64, i64) {
    let constraints: Vec<Constraint> = data
        .lines()
        .filter(|l| !l.is_empty())
        .map(parse_line)
        .collect();

    let pos = resolve_all(&constraints);
    pos["SHOVEL"]
}

/// Part 2 : coordonnées du nœud X.
fn part2(data: &str) -> (i64, i64) {
    let constraints: Vec<Constraint> = data
        .lines()
        .filter(|l| !l.is_empty())
        .map(parse_line)
        .collect();

    let pos = resolve_all(&constraints);
    pos["X"]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_at() {
        let def = parse_line("HGQGNM is at 19062,14807");
        assert!(matches!(def, Constraint::At { name: _, x: 19062, y: 14807 }));
    }

    #[test]
    fn parse_from() {
        let def = parse_line("SCVD is -420,+229 from SNV");
        match &def {
            Constraint::From { name, dx, dy, other } => {
                assert_eq!(name, "SCVD");
                assert_eq!(*dx, -420);
                assert_eq!(*dy, 229);
                assert_eq!(other, "SNV");
            }
            _ => panic!("expected From"),
        }
    }

    #[test]
    fn parse_between() {
        let def = parse_line("DQG is between GRH and BQ");
        match &def {
            Constraint::Between { name, a, b } => {
                assert_eq!(name, "DQG");
                assert_eq!(a, "GRH");
                assert_eq!(b, "BQ");
            }
            _ => panic!("expected Between"),
        }
    }

    #[test]
    fn resolve_simple() {
        let constraints = vec![
            parse_line("A is at 10,20"),
            parse_line("B is +4,0 from A"),
            parse_line("C is between A and B"),
        ];
        let pos = resolve_all(&constraints);
        assert_eq!(pos["A"], (10, 20));
        assert_eq!(pos["B"], (14, 20));
        assert_eq!(pos["C"], (12, 20));
    }

    #[test]
    fn resolve_cycle() {
        // Cycle que le BFS simple ne peut pas résoudre :
        // P=(0,0), Q=R+(2,0), S=(P+Q)/2, T=S+(1,0), R=T+(3,0)
        // Solution: Q=12, R=10, S=6, T=7
        let constraints = vec![
            parse_line("P is at 0,0"),
            parse_line("Q is +2,0 from R"),
            parse_line("S is between P and Q"),
            parse_line("T is +1,0 from S"),
            parse_line("R is +3,0 from T"),
        ];
        let pos = resolve_all(&constraints);
        assert_eq!(pos["P"], (0, 0));
        assert_eq!(pos["Q"], (12, 0));
        assert_eq!(pos["R"], (10, 0));
        assert_eq!(pos["S"], (6, 0));
        assert_eq!(pos["T"], (7, 0));
    }
}

pub fn run() {
    let data = common::read_input(2026, 7);

    let (x, y) = part1(&data);
    common::report(7, 1, "", format!("({}, {})", x, y));

    let (x, y) = part2(&data);
    common::report(7, 2, "", format!("({}, {})", x, y));
}
