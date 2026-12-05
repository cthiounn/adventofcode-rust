use crate::common;
use itertools::Itertools;
use std::collections::HashSet;

/// Un bouton du micro-ondes "fancy".
///
/// `#[derive(...)]` génère automatiquement les implémentations :
/// - `Debug` : permet d'afficher avec `{:?}`
/// - `Clone` : permet de copier avec `.clone()`
/// - `PartialEq, Eq` : permet de comparer avec `==`
#[derive(Debug, Clone, PartialEq, Eq)]
enum Button {
    /// `[*N]` — multiplie l'affichage par N.
    Multiply(u64),
    /// `[bksp]` — supprime le dernier chiffre (123 → 12, 5 → 0).
    Backspace,
    /// `[D1->D2]` — remplace tous les chiffres D1 par D2 (101 avec [1->8] → 808).
    ReplaceDigit { from: u64, to: u64 },
    /// `[N]` — ajoute le chiffre N à droite (5 avec [3] → 53, 0 avec [3] → 3).
    AppendDigit(u64),
    /// `[/N]` — divise par N en arrondissant vers le bas (118 / 7 → 16).
    Divide(u64),
    /// `[oct]` — remplace l'affichage par sa représentation octale (123 → "173" → 173).
    Octal,
}

/// Parse un bouton depuis son contenu interne (sans les crochets).
///
/// Exemples : `*9` → Multiply(9), `bksp` → Backspace, `1->9` → ReplaceDigit{1, 9}
fn parse_button(inner: &str) -> Button {
    // Cas des mots-clés fixes
    match inner {
        "bksp" => return Button::Backspace,
        "oct" => return Button::Octal,
        _ => {}
    }

    // `strip_prefix` retire le préfixe si présent, sinon renvoie None.
    // `if let Some(...)` = "si le préfixe est présent, extrais le reste".
    if let Some(rest) = inner.strip_prefix('*') {
        return Button::Multiply(rest.parse().expect("invalid multiply operand"));
    }
    if let Some(rest) = inner.strip_prefix('/') {
        return Button::Divide(rest.parse().expect("invalid divide operand"));
    }

    // `[1->9]` : split sur "->" donne ("1", "9")
    if let Some((from, to)) = inner.split_once("->") {
        return Button::ReplaceDigit {
            from: from.parse().expect("invalid replace digit"),
            to: to.parse().expect("invalid replace digit"),
        };
    }

    // Sinon c'est un simple chiffre : [5] → AppendDigit(5)
    Button::AppendDigit(inner.parse().expect("invalid digit"))
}

/// Parse une ligne de boutons : `[*9] [bksp] [1] [/3] [oct]`
///
/// `split_whitespace()` découpe sur les espaces → un token par bouton.
/// `strip_prefix('[')` / `strip_suffix(']')` retirent les crochets.
/// `and_then` enchaîne : si strip_prefix échoue, on n'essaie pas strip_suffix.
/// `collect()` transforme l'itérateur de résultats en Vec.
fn parse_buttons(line: &str) -> Vec<Button> {
    line.split_whitespace()
        .map(|token| {
            let inner = token
                .strip_prefix('[')
                .and_then(|s| s.strip_suffix(']'))
                .expect("malformed button token");
            parse_button(inner)
        })
        .collect()
}

/// Applique un bouton à un nombre et renvoie le nouveau nombre.
fn apply(num: u64, btn: &Button) -> u64 {
    match btn {
        Button::Multiply(n) => num * n,
        Button::Backspace => num / 10, // division entière = retire le dernier chiffre
        Button::ReplaceDigit { from, to } => {
            // Convertit en chaîne, remplace chaque chiffre, reconstruit le nombre.
            // Ex : 101 avec from=1, to=8 → "101" → "808" → 808
            num.to_string()
                .chars()
                .map(|c| {
                    let d = (c as u64) - '0' as u64; // caractère → valeur 0-9
                    if d == *from { *to } else { d }
                })
                .fold(0, |acc, d| acc * 10 + d) // reconstruit le nombre chiffre par chiffre
        }
        Button::AppendDigit(d) => num * 10 + d, // 5 avec d=3 → 53
        Button::Divide(n) => num / n,           // division entière (arrondi bas)
        Button::Octal => {
            // `{:o}` = format octal. 8 → "10", 511 → "777"
            // On reparse cette chaîne comme un nombre décimal.
            format!("{:o}", num).parse().expect("octal overflow")
        }
    }
}

/// Applique une séquence de boutons à partir d'un nombre initial.
///
/// `fold` = accumulation : on part de `start` et on applique chaque bouton à tour de rôle.
/// Ex : start=0, boutons=[App(9), Mul(9)] → 0 → 9 → 81
fn apply_sequence<'a>(start: u64, buttons: impl Iterator<Item = &'a Button>) -> u64 {
    buttons.fold(start, |num, btn| apply(num, btn))
}

/// Part 1 : somme de tous les nombres atteignables en **au plus 3 appuis**.
///
/// On peut appuyer sur n'importe quel bouton, y compris plusieurs fois le même.
/// Donc pour k appuis, on a un produit cartésien (toutes les séquences de longueur k).
///
/// Ex : 2 boutons [A, B] → k=2 donne [A,A], [A,B], [B,A], [B,B]
fn part1(data: &str) -> i64 {
    let buttons = parse_buttons(data);

    // (0..=3) : on essaie k = 0, 1, 2, 3 appuis
    // (0..k).map(|_| buttons.iter()) : crée k itérateurs identiques (un par position)
    // .multi_cartesian_product() : toutes les combinaisons avec répétition
    //   k=0 → une seule séquence vide
    //   k=1 → [b] pour chaque bouton b
    //   k=2 → [b1, b2] pour chaque paire
    //   k=3 → [b1, b2, b3] pour chaque trio
    // .flat_map : aplatis tous les k en un seul flux
    // HashSet : élimine les doublons (plusieurs séquences peuvent donner le même résultat)
    let all: HashSet<u64> = (0..=3)
        .flat_map(|k| (0..k).map(|_| buttons.iter()).multi_cartesian_product())
        .map(|seq| apply_sequence(0, seq.iter().copied()))
        .collect();

    // Somme de toutes les valeurs uniques
    // .iter() sur un HashSet donne des &u64, |&x| déstructure pour avoir x: u64
    all.iter().map(|&x| x as i64).sum()
}

/// Part 2 : somme de tous les nombres atteignables avec un nombre illimité d'appuis,
/// à condition que l'affichage ne dépasse **jamais 5 chiffres** (valeur < 100_000).
///
/// C'est un BFS (parcours en largeur) :
/// - On part de 0
/// - On essaie chaque bouton depuis chaque état atteint
/// - Si le résultat a < 5 chiffres et n'a pas encore été vu, on l'ajoute à la file
/// - On s'arrête quand plus aucun nouveau nombre n'est atteignable
fn part2(data: &str) -> i64 {
    let buttons = parse_buttons(data);

    // 5 chiffres max → valeur max = 9999, donc on borne à 10_000
    const MAX: usize = 10_000;

    // Table de marque : visited[i] = true si le nombre i a déjà été atteint
    // vec![false; MAX] crée un Vec de MAX booléens à false
    let mut visited = vec![false; MAX];

    // File pour le BFS (premier entré, premier sorti)
    let mut queue: std::collections::VecDeque<usize> = std::collections::VecDeque::new();

    // On commence à 0
    queue.push_back(0);
    visited[0] = true;

    // Tant qu'il reste des nombres à explorer dans la file :
    while let Some(num) = queue.pop_front() {
        // On essaie chaque bouton depuis cet état
        for btn in &buttons {
            let next = apply(num as u64, btn);
            // Si le résultat est valide (≤ 5 chiffres) et qu'on ne l'a pas encore vu :
            if next < MAX as u64 && !visited[next as usize] {
                visited[next as usize] = true;
                queue.push_back(next as usize);
            }
        }
    }

    // Somme de tous les nombres atteignables :
    // .iter() → &bool, .enumerate() → (indice, &bool)
    // .filter(|(_, v)| **v) → garde les indices où visited == true
    //   (v est &&bool car on itère sur une référence à la tuple, d'où le double déréférencement)
    // .map(|(i, _)| i as i64) → prend l'indice (le nombre) et le caste
    // .sum() → total
    visited
        .iter()
        .enumerate()
        .filter(|(_, v)| **v)
        .map(|(i, _)| i as i64)
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_single_buttons() {
        assert_eq!(parse_button("*9"), Button::Multiply(9));
        assert_eq!(parse_button("bksp"), Button::Backspace);
        assert_eq!(parse_button("1->9"), Button::ReplaceDigit { from: 1, to: 9 });
        assert_eq!(parse_button("9"), Button::AppendDigit(9));
        assert_eq!(parse_button("0->6"), Button::ReplaceDigit { from: 0, to: 6 });
        assert_eq!(parse_button("*8"), Button::Multiply(8));
        assert_eq!(parse_button("2"), Button::AppendDigit(2));
        assert_eq!(parse_button("/3"), Button::Divide(3));
        assert_eq!(parse_button("oct"), Button::Octal);
    }

    #[test]
    fn parse_line() {
        let buttons = parse_buttons("[*9] [bksp] [1->9] [9] [0->6] [*8] [2] [/3] [oct]");
        assert_eq!(buttons.len(), 9);
        assert_eq!(buttons[0], Button::Multiply(9));
        assert_eq!(buttons[1], Button::Backspace);
        assert_eq!(buttons[2], Button::ReplaceDigit { from: 1, to: 9 });
        assert_eq!(buttons[3], Button::AppendDigit(9));
        assert_eq!(buttons[4], Button::ReplaceDigit { from: 0, to: 6 });
        assert_eq!(buttons[5], Button::Multiply(8));
        assert_eq!(buttons[6], Button::AppendDigit(2));
        assert_eq!(buttons[7], Button::Divide(3));
        assert_eq!(buttons[8], Button::Octal);
    }

    #[test]
    fn apply_multiply() {
        assert_eq!(apply(3, &Button::Multiply(4)), 12);
    }

    #[test]
    fn apply_backspace() {
        assert_eq!(apply(123, &Button::Backspace), 12);
        assert_eq!(apply(7, &Button::Backspace), 0);
    }

    #[test]
    fn apply_replace_digit() {
        assert_eq!(apply(121, &Button::ReplaceDigit { from: 1, to: 9 }), 929);
        assert_eq!(apply(100, &Button::ReplaceDigit { from: 1, to: 0 }), 0);
        assert_eq!(apply(100, &Button::ReplaceDigit { from: 0, to: 6 }), 166);
    }

    #[test]
    fn apply_append_digit() {
        assert_eq!(apply(12, &Button::AppendDigit(3)), 123);
        assert_eq!(apply(0, &Button::AppendDigit(7)), 7);
    }

    #[test]
    fn apply_divide() {
        assert_eq!(apply(10, &Button::Divide(3)), 3);
        assert_eq!(apply(7, &Button::Divide(2)), 3);
    }

    #[test]
    fn apply_octal() {
        assert_eq!(apply(8, &Button::Octal), 10);
        assert_eq!(apply(511, &Button::Octal), 777);
        assert_eq!(apply(0, &Button::Octal), 0);
    }

    #[test]
    fn apply_sequence_test() {
        let buttons = parse_buttons("[*2] [5] [/3]");
        // start=1: 1*2=2, 2→25, 25/3=8
        assert_eq!(apply_sequence(1, buttons.iter()), 8);
    }

    #[test]
    fn part1_example() {
        // Exemple de la spec : 6 boutons, somme = 4268
        let data = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!(part1(data), 4268);
    }
}

pub fn run() {
    let data = common::read_input(2026, 5);

    let answer = part1(&data);
    common::report(5, 1, "sum of reachable numbers (≤ 3 presses)", answer);

    let answer = part2(&data);
    common::report(5, 2, "sum of reachable numbers (< 5 digits)", answer);
}
