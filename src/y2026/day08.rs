use crate::common;

/// Entrée parsée : un petit ensemble de champs `Clé: valeur`.
#[derive(Debug)]
struct Puzzle {
    seed: String,
    password_start: usize,
    password_length: usize,
}

/// Parse une entrée de la forme :
/// ```text
/// Seed: abcde
/// Password start: 60
/// Password length: 8
/// ```
fn parse(data: &str) -> Puzzle {
    let mut seed = None;
    let mut password_start = None;
    let mut password_length = None;

    for line in common::non_empty_lines(data) {
        let (key, value) = line
            .split_once(": ")
            .unwrap_or_else(|| panic!("ligne malformée : {line}"));
        match key {
            "Seed" => seed = Some(value.to_string()),
            "Password start" => password_start = Some(value.parse().unwrap()),
            "Password length" => password_length = Some(value.parse().unwrap()),
            _ => panic!("clé inconnue : {key}"),
        }
    }

    Puzzle {
        seed: seed.expect("Seed manquant"),
        password_start: password_start.expect("Password start manquant"),
        password_length: password_length.expect("Password length manquant"),
    }
}

/// Nombre triangulaire T(k) = k(k+1)/2 : 0, 1, 3, 6, 10, 15, 21, …
fn tri(k: u64) -> u64 {
    k * (k + 1) / 2
}

/// Racine carrée entière par la méthode de Newton.
///
/// On évite l'approximation `f64` : l'arithmétique entière reste exacte
/// quelle que soit l'échelle, alors que les floats ne sont exacts que
/// pour les entiers ≤ 2^53 ≈ 9·10^15.
fn isqrt(n: u64) -> u64 {
    if n == 0 {
        return 0;
    }
    let mut x = n;
    let mut y = (x + 1) / 2;
    while y < x {
        x = y;
        y = (x + n / x) / 2;
    }
    x
}

/// Étend la graine avec l'algorithme d'extension de chaîne (construction
/// directe, vers l'avant).
///
/// À l'étape N (1-based), les N lettres qui commencent à la Nième lettre
/// de la chaîne courante sont copiées *en ordre inverse* à la fin. Les
/// étapes se répètent jusqu'à ce que la chaîne fasse au moins `needed`
/// lettres.
///
/// Exemple (graine `abcde`) :
/// ```text
/// étape 1 : abcde    + inverse("a")   = abcdea
/// étape 2 : abcdea   + inverse("bc")  = abcdeacb
/// étape 3 : abcdeacb + inverse("cde") = abcdeacbedc
/// ```
fn extend(seed: &str, needed: usize) -> String {
    let mut s: Vec<char> = seed.chars().collect();
    let mut n = 1;
    while s.len() < needed {
        // Étape N : N lettres à partir de la Nième lettre (index n - 1).
        let window: Vec<char> = s[n - 1..n - 1 + n].iter().rev().copied().collect();
        s.extend(window);
        n += 1;
    }
    s.into_iter().collect()
}

/// La lettre en position `p` (0-based) de la chaîne étendue, trouvée en
/// remontant *vers l'arrière* depuis `p` jusqu'à la graine, au lieu de
/// construire la chaîne (~10^14 lettres en partie 2 — ~100 To !).
///
/// Trois faits rendent cela possible :
///
/// 1. **Localiser l'étape** — après l'étape k, la chaîne mesure
///    L(k) = seed_len + T(k) (nombres triangulaires). La position `p`
///    (au-delà de la graine) a donc été écrite par une seule étape : le
///    k tel que L(k-1) ≤ p < L(k). On le trouve en inversant le nombre
///    triangulaire avec une racine carrée entière.
///
/// 2. **Défaire l'inversion** — l'étape k copie la fenêtre s[k-1 .. 2k-2]
///    *inversée* sur le nouveau bloc de k lettres. La lettre à l'offset j
///    dans ce bloc a donc été copiée depuis l'index 2k-2-j de la chaîne
///    *avant* l'étape k.
///
/// 3. **Réduction doubly exponentielle** — chaque saut ramène p ≈ P à
///    p ≈ 2·√(2P). Une position proche de 10^14 atteint la graine en
///    seulement ~6 sauts :
///
///    ~10^14 → ~2·10^7 → ~1.3·10^4 → ~3·10^2 → ~50 → graine
///
/// ### Exemple concret (graine `abcde`, m = 5)
///
/// On cherche la position 59 (0-based), c'est-à-dire la première lettre
/// 'd' du mot de passe de l'exemple :
///
/// ```text
/// p = 59 : d = 59 - 5 = 54
///          T(9) = 45 ≤ 54 < T(10) = 55    → k = 10
///          j = 54 - 45 = 9
///          index source = 2·10 - 2 - 9 = 9
///
/// p =  9 : d = 9 - 5 = 4
///          T(2) = 3 ≤ 4 < T(3) = 6        → k = 3
///          j = 4 - 3 = 1
///          index source = 2·3 - 2 - 1 = 3
///
/// p =  3 : 3 < 5 (longueur de la graine) → seed[3] = 'd'  ✅
/// ```
///
/// Vérification avec le diagramme de l'énoncé : la position 59 est la
/// dernière lettre du bloc de l'étape 10 (positions 50..59). L'étape 10
/// copie la fenêtre s[9..19) = "dccaedebca" inversée → "acbedeaccd" ; sa
/// dernière lettre est bien 'd', qui provient de l'index 9. ✓
fn char_at(puzzle: &Puzzle, p: u64) -> char {
    let seed: Vec<char> = puzzle.seed.chars().collect();
    let m = seed.len() as u64;
    let mut p = p;
    loop {
        if p < m {
            return seed[p as usize];
        }
        let d = p - m;

        // Quelle étape a écrit la position p ? L'étape k ajoute son bloc
        // juste après L(k-1) = m + T(k-1) lettres, donc p appartient au k
        // tel que T(k-1) ≤ d < T(k). On approxime, puis on corrige.
        let mut k = (isqrt(8 * d + 1) + 1) / 2;
        while tri(k - 1) > d {
            k -= 1;
        }
        while tri(k) <= d {
            k += 1;
        }

        // Offset de p dans le bloc ajouté par l'étape k, et l'index dont
        // elle a été copiée dans la chaîne avant l'étape k (fenêtre
        // inversée : le j-ième du bloc vient du 2k-2-j-ième avant).
        let j = d - tri(k - 1);
        p = 2 * k - 2 - j;
    }
}

/// Partie 1 — le mot de passe : `password_length` lettres à partir de la
/// lettre numéro `password_start` (1-based) de la chaîne étendue.
fn part1(data: &str) -> String {
    let p = parse(data);
    // Start 1-based => index 0-based ; la chaîne doit atteindre cette
    // dernière lettre.
    let needed = p.password_start + p.password_length - 1;
    let s = extend(&p.seed, needed);
    s.chars()
        .skip(p.password_start - 1)
        .take(p.password_length)
        .collect()
}

/// Partie 2 — le même mot de passe, mais avec "Password start" décalé de
/// 100000000000000 (10^14, soit 1 suivi de 14 zéros).
///
/// Construire la chaîne vers l'avant demanderait ~14 millions d'étapes et
/// une chaîne d'environ 100 téraoctets : impossible. Chaque lettre du mot
/// de passe est donc localisée en remontant vers l'arrière avec `char_at`
/// — ~6 sauts par lettre, sans jamais construire la chaîne.
fn part2(data: &str) -> String {
    let mut p = parse(data);
    // Énoncé : « You need to add 100000000000000 to the "Password start"
    // value. » — 100_000_000_000_000 = 10^14 (14 zéros, pas 15 !).
    p.password_start += 100_000_000_000_000;
    (0..p.password_length)
        .map(|i| char_at(&p, (p.password_start - 1 + i) as u64))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
Seed: abcde
Password start: 60
Password length: 8
";

    #[test]
    fn parse_fields() {
        let p = parse(EXAMPLE);
        assert_eq!(p.seed, "abcde");
        assert_eq!(p.password_start, 60);
        assert_eq!(p.password_length, 8);
    }

    #[test]
    fn extend_matches_diagram() {
        // Premières étapes du diagramme de l'énoncé.
        assert_eq!(extend("abcde", 6), "abcdea");
        assert_eq!(extend("abcde", 8), "abcdeacb");
        assert_eq!(extend("abcde", 11), "abcdeacbedc");
    }

    /// Nombres triangulaires et racines carrées entières.
    #[test]
    fn tri_and_isqrt() {
        assert_eq!(tri(0), 0);
        assert_eq!(tri(10), 55);
        assert_eq!(isqrt(0), 0);
        assert_eq!(isqrt(8), 2);
        assert_eq!(isqrt(9), 3);
        assert_eq!(isqrt(441), 21); // 8 * T(10) + 1 = 441
    }

    /// La remontée arrière doit reproduire exactement la chaîne construite
    /// vers l'avant : on compare les deux méthodes sur les 71 positions
    /// de l'exemple.
    #[test]
    fn char_at_matches_built_string() {
        let p = parse(EXAMPLE);
        let full = extend("abcde", 71);
        let chars: Vec<char> = full.chars().collect();
        for i in 0..chars.len() {
            assert_eq!(char_at(&p, i as u64), chars[i], "position {i}");
        }
    }

    /// Contre-vérification à plus grande échelle : la position 100 000 est
    /// encore construisable vers l'avant (~447 étapes), ce qui permet de
    /// comparer les deux méthodes au-delà de l'exemple.
    #[test]
    fn char_at_at_medium_scale() {
        let p = parse(EXAMPLE);
        let pos = 100_000;
        let full = extend("abcde", pos + 1);
        assert_eq!(char_at(&p, pos as u64), full.chars().nth(pos).unwrap());
    }

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "dceacbed");
    }

    /// Le même mot de passe que la partie 1, mais lu lettre par lettre via
    /// `char_at` (sans construire la chaîne).
    #[test]
    fn char_at_reads_example_password() {
        let p = parse(EXAMPLE);
        let password: String = (p.password_start - 1..p.password_start + p.password_length - 1)
            .map(|i| char_at(&p, i as u64))
            .collect();
        assert_eq!(password, "dceacbed");
    }
}

pub fn run() {
    let data = common::read_input(2026, 8);

    common::report(8, 1, "password", part1(&data));
    common::report(8, 2, "password", part2(&data));
}
