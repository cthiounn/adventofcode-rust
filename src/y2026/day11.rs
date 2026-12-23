use crate::common;

// ---------------------------------------------------------------------------
// Partie 1 — logiciel de logistique d'entrepôt : une machine à un registre,
// l'accumulateur `acc`, initialisé au numéro d'article `2026`. Deux
// instructions :
//
// - `acc = acc + X` : ajoute X (éventuellement négatif) ;
// - `acc = X - acc` : soustrait `acc` de X.
//
// Chacune peut être gardée par une condition `if acc < Y` ou
// `if acc > Y` — évaluée sur `acc` AVANT exécution ; sinon l'instruction
// est sautée. On exécute le programme de haut en bas, une seule passe, et
// on rapporte la valeur finale de `acc`.
// ---------------------------------------------------------------------------

/// Une instruction : opération + condition optionnelle sur l'accumulateur.
struct Instr {
    /// `true` pour `acc = acc + X`, `false` pour `acc = X - acc`.
    is_add: bool,
    /// Opérande X (peut être négatif, ex. `acc + -8`).
    x: i64,
    /// Condition optionnelle : `Some((true, y))` = `if acc > Y`,
    /// `Some((false, y))` = `if acc < Y`.
    cond: Option<(bool, i64)>,
}

/// Analyse une ligne du programme.
fn parse_instr(line: &str) -> Instr {
    // La condition éventuelle est séparée du corps par " if ".
    let (body, cond) = match line.split_once(" if ") {
        Some((b, c)) => (b, Some(c)),
        None => (line, None),
    };
    let cond = cond.map(|c| {
        if let Some(y) = c.strip_prefix("acc > ") {
            (true, y.trim().parse().expect("nombre dans la condition"))
        } else {
            let y = c
                .strip_prefix("acc < ")
                .expect("condition `acc <` ou `acc >` attendue");
            (false, y.trim().parse().expect("nombre dans la condition"))
        }
    });

    // Corps : `acc = <expr>` ; expr est soit `acc + X`, soit `X - acc`.
    let rhs = body
        .strip_prefix("acc =")
        .expect("forme `acc = ...` attendue")
        .trim();
    let (is_add, x) = if let Some(x) = rhs.strip_prefix("acc + ") {
        (true, x.trim().parse().expect("nombre après `acc +`"))
    } else {
        let x = rhs
            .strip_suffix(" - acc")
            .expect("forme `acc + X` ou `X - acc` attendue");
        (false, x.trim().parse().expect("nombre avant `- acc`"))
    };
    Instr { is_add, x, cond }
}

/// Exécute le programme une passe depuis `start` ; renvoie `acc` final.
fn run_program(program: &[Instr], start: i64) -> i64 {
    let mut acc = start;
    for ins in program {
        if let Some((gt, y)) = ins.cond {
            let ok = if gt { acc > y } else { acc < y };
            if !ok {
                continue; // condition fausse : instruction sautée
            }
        }
        acc = if ins.is_add { acc + ins.x } else { ins.x - acc };
    }
    acc
}

/// Numéro d'article à localiser : l'énoncé impose `2026` (le nom de
/// l'année — l'« official North Pole hard copy of pi »).
const ITEM: i64 = 2026;

/// Partie 1 — ID de localisation renvoyé par le logiciel pour l'article
/// `ITEM` : valeur finale de l'accumulateur après une passe du programme.
fn part1(data: &str) -> i64 {
    let program: Vec<Instr> = common::non_empty_lines(data)
        .into_iter()
        .map(parse_instr)
        .collect();
    run_program(&program, ITEM)
}

// ---------------------------------------------------------------------------
// Partie 2 — le logiciel est inversé : il reçoit un ID de localisation en
// entrée et renvoie le numéro d'article. Combien d'entiers (tous les
// entiers, positifs ou négatifs) produisent l'article 2026 en sortie ?
//
// On remonte le programme À L'ENVERS. On part de la valeur finale voulue
// (`ITEM`) et, instruction par instruction (de la dernière vers la première),
// on calcule l'ensemble des valeurs que l'accumulateur « doit » contenir à
// ce point pour aboutir à `ITEM`.
//
// Chaque instruction est une isométrie de ℤ (`acc ↦ acc + X` de pente +1, ou
// `acc ↦ X - acc` de pente -1), éventuellement gardée par une condition.
// L'image réciproque d'un intervalle par une isométrie est un intervalle ;
// une condition le coupe en deux :
//   - région « condition VRAIE »  : l'instruction s'exécute ;
//   - région « condition FAUSSE » : l'instruction est sautée (acc inchangé).
// Chaque région est encore un intervalle (éventuellement vide). L'ensemble
// des valeurs requises reste donc une UNION D'INTERVALLES, qu'on garde
// triée et fusionnée (les intervalles qui se touchent sont unis).
//
// Si l'on suivait les valeurs une à une, cet ensemble croît de façon
// exponentielle (jusqu'à 2^(nb de conditions) valeurs) et fait exploser la
// mémoire. Mais ses valeurs forment des intervalles entiers denses, dont le
// nombre reste modeste ici (~10^5) : on ne stocke que les bornes, d'où un
// coût quasi linéaire en la taille du programme.
// ---------------------------------------------------------------------------

/// Fusionne une liste d'intervalles [`lo`, `hi`] triés par borne
/// inférieure : les intervalles qui se touchent ou se chevauchent sont unis.
/// Les intervalles vides (`lo > hi`) sont écartés.
fn merge_intervals(intervals: &mut Vec<(i128, i128)>) {
    if intervals.len() <= 1 {
        return;
    }
    intervals.sort_by_key(|&(lo, _)| lo);
    let mut out: Vec<(i128, i128)> = Vec::with_capacity(intervals.len());
    for (lo, hi) in intervals.iter().copied() {
        if lo > hi {
            continue; // intervalle vide
        }
        match out.last_mut() {
            // Se chevauche ou est adjacent → on étend l'intervalle courant.
            Some(last) if lo <= last.1 + 1 => {
                if hi > last.1 {
                    last.1 = hi;
                }
            }
            _ => out.push((lo, hi)),
        }
    }
    *intervals = out;
}

/// Tous les intervalles d'IDs de localisation (entiers relatifs, quel que
/// soit leur signe) qui produisent l'article `ITEM`. Triés, disjoints, non
/// adjacents.
fn location_intervals(program: &[Instr]) -> Vec<(i128, i128)> {
    // Valeurs requises avant la dernière instruction : `{ITEM}`.
    let mut cur = vec![(ITEM as i128, ITEM as i128)];

    for ins in program.iter().rev() {
        let x = ins.x as i128;
        let mut next: Vec<(i128, i128)> = Vec::with_capacity(cur.len() * 2);
        for &(lo, hi) in cur.iter() {
            let Some((gt, y)) = ins.cond else {
                // Sans condition : l'instruction s'exécute toujours.
                // acc_avant ↦ acc_après est une isométrie ; son image
                // réciproque de [`lo`, `hi`] est un intervalle.
                let iv = if ins.is_add {
                    (lo - x, hi - x)
                } else {
                    (x - hi, x - lo)
                };
                next.push(iv);
                continue;
            };
            let y = y as i128;

            // Branche « exécution » : l'instruction s'applique, donc
            // acc_après = f(acc_avant) ∈ [`lo`, `hi`], et la condition doit
            // être VRAIE sur acc_avant. Image réciproque (un intervalle)
            // coupée par la condition (un rayon).
            let (mut elo, mut ehi) = if ins.is_add {
                (lo - x, hi - x)
            } else {
                (x - hi, x - lo)
            };
            if gt {
                if elo < y + 1 {
                    elo = y + 1;
                } // acc_avant ≥ y + 1
            } else if ehi > y - 1 {
                ehi = y - 1; // acc_avant ≤ y - 1
            }
            if elo <= ehi {
                next.push((elo, ehi));
            }

            // Branche « saut » : l'instruction est ignorée, donc
            // acc_après = acc_avant ∈ [`lo`, `hi`], et la condition doit
            // être FAUSSE sur acc_avant.
            let (slo, shi) = if gt {
                (lo, hi.min(y)) // condition `> y` fausse : acc_avant ≤ y
            } else {
                (lo.max(y), hi) // condition `< y` fausse : acc_avant ≥ y
            };
            if slo <= shi {
                next.push((slo, shi));
            }
        }
        merge_intervals(&mut next);
        cur = next;
        if cur.is_empty() {
            break; // plus aucune valeur requise : il n'y a aucune solution
        }
    }

    cur
}

/// Nombre d'entiers dont l'image par le programme est `ITEM` : somme des
/// longueurs des intervalles d'IDs (bornes incluses).
fn count_locations(program: &[Instr]) -> i128 {
    location_intervals(program).iter().map(|&(lo, hi)| hi - lo + 1).sum()
}

/// Partie 2 — nombre d'IDs de localisation (entiers, positifs ou négatifs)
/// qui produisent le numéro d'article `ITEM`.
fn part2(data: &str) -> i128 {
    let program: Vec<Instr> = common::non_empty_lines(data)
        .into_iter()
        .map(parse_instr)
        .collect();
    count_locations(&program)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Programme de l'exemple de l'énoncé.
    const EXAMPLE: &str = "\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

    #[test]
    fn example_from_statement() {
        // L'énoncé : article 2026 → ID de localisation 3545.
        assert_eq!(part1(EXAMPLE), 3545);
    }

    #[test]
    fn mini_example_from_text() {
        // « Si l'accumulateur contient 11, `acc = acc + -3` le passe à 8,
        // puis `acc = 93 - acc` à 85. »
        let program: Vec<Instr> = ["acc = acc + -3", "acc = 93 - acc"]
            .iter()
            .map(|&l| parse_instr(l))
            .collect();
        assert_eq!(run_program(&program, 11), 85);
    }

    #[test]
    fn condition_re_evaluated_each_run() {
        // « `acc = acc + 10 if acc < 100` depuis 90 donne 100 ; exécuté une
        // seconde fois, il ne fait rien. »
        let program: Vec<Instr> = ["acc = acc + 10 if acc < 100"]
            .iter()
            .map(|&l| parse_instr(l))
            .collect();
        let once = run_program(&program, 90);
        assert_eq!(once, 100);
        // Relancer le même programme depuis 100 : la condition est fausse.
        assert_eq!(run_program(&program, once), 100);
    }

    #[test]
    fn parses_negatives_and_conditions() {
        let ins = parse_instr("acc = acc + -8 if acc > 1554");
        assert!(ins.is_add);
        assert_eq!(ins.x, -8);
        assert_eq!(ins.cond, Some((true, 1554)));
        let ins = parse_instr("acc = 2109 - acc if acc > 1055");
        assert!(!ins.is_add);
        assert_eq!(ins.x, 2109);
        assert_eq!(ins.cond, Some((true, 1055)));
        let ins = parse_instr("acc = acc + 48 if acc < 460");
        assert_eq!(ins.cond, Some((false, 460)));
    }

    /// Les 40 IDs de l'énoncé (partie 2), un à un.
    const EXAMPLE_IDS: &[i128] = &[
        412, 415, 416, 421, 422, 423, 424, 429, 430, 433, 438, 441, 442, 447, 448, 449, 450,
        455, 456, 459, 460, 463, 464, 469, 470, 471, 472, 477, 478, 481, 486, 489, 490, 495,
        496, 497, 498, 503, 504, 507,
    ];

    /// Ces mêmes 40 IDs, regroupés en intervalles (représentation compacte).
    const EXAMPLE_INTERVALS: &[(i128, i128)] = &[
        (412, 412), (415, 416), (421, 424), (429, 430), (433, 433), (438, 438), (441, 442),
        (447, 450), (455, 456), (459, 460), (463, 464), (469, 472), (477, 478), (481, 481),
        (486, 486), (489, 490), (495, 498), (503, 504), (507, 507),
    ];

    fn example_program() -> Vec<Instr> {
        common::non_empty_lines(EXAMPLE).into_iter().map(parse_instr).collect()
    }

    #[test]
    fn example_part2_ids() {
        // Exactement les 40 IDs de l'énoncé (19 intervalles), et chacun
        // produit vraiment 2026.
        let program = example_program();
        let intervals = location_intervals(&program);
        assert_eq!(intervals, EXAMPLE_INTERVALS);
        // Les intervalles recouvrent exactement la liste des 40 IDs.
        let flat: Vec<i128> = intervals
            .iter()
            .flat_map(|&(lo, hi)| lo..=hi)
            .collect();
        assert_eq!(flat, EXAMPLE_IDS);
        for &x in EXAMPLE_IDS {
            assert_eq!(run_program(&program, x as i64), ITEM);
        }
    }

    #[test]
    fn example_part2_brute_force() {
        // Contre-épreuve indépendante : force brute sur une fenêtre
        // couvrant tous les IDs de l'exemple (412…507).
        let program = example_program();
        let brute: Vec<i128> = (400i64..=520)
            .filter(|&x| run_program(&program, x) == ITEM)
            .map(i128::from)
            .collect();
        assert_eq!(brute, EXAMPLE_IDS.to_vec());
    }

    #[test]
    fn negative_ids_supported() {
        // `5 - x = 2026` → x = -2021 : les IDs négatifs comptent.
        let program: Vec<Instr> = ["acc = 5 - acc"].iter().map(|&l| parse_instr(l)).collect();
        assert_eq!(location_intervals(&program), vec![(-2021, -2021)]);
        assert_eq!(count_locations(&program), 1);
    }

    #[test]
    fn guard_splits_domain() {
        // x < 0 : acc = x puis 7 - x = 2026 → x = -2019 (dans la région).
        // x ≥ 0 : instruction sautée, 7 - x = 2026 → x = -2019 (hors région).
        let program: Vec<Instr> = ["acc = acc + 0 if acc < 0", "acc = 7 - acc"]
            .iter()
            .map(|&l| parse_instr(l))
            .collect();
        assert_eq!(location_intervals(&program), vec![(-2019, -2019)]);
    }
}

pub fn run() {
    let data = common::read_input(2026, 11);

    common::report(11, 1, "location", part1(&data));
    common::report(11, 2, "location_ids", part2(&data));
}