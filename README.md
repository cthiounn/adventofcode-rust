# Advent of Code en Rust 🦀

Résolution des puzzles [Advent of Code](https://adventofcode.com/) en Rust, assistée par une IA (assistant de code).

## But

**Apprendre Rust** : 

- découvrir les idiomes du langage (ownership, pattern matching, traits, iterators…),
- se faire la main sur des exercices variés,
- comprendre les réponses proposées par l'IA plutôt que de les coller.

## ⚠️ À savoir

- **Usage purement pédagogique** 
- L'IA est un **tuteur**, pas un résolveur silencieux : les solutions sont réexpliquées, modifiées et réécrites pour servir l'apprentissage.

## Organisation

```
src/
  y2025/          # puzzles de l'édition 2025
  y2026/          # puzzles de l'édition 2026
input/
  2025/           # entrées locales 2025 (ignorées par git)
  2026/           # entrées locales 2026 (ignorées par git)
```

Chaque jour vit dans son propre module (`day01`, `day02`, …). Les entrées de puzzle sont liées à un compte AoC personnel et **restent hors du dépôt**.

## Lancer un jour

Le programme prend l'année et le jour en arguments :

```bash
cargo run -- 2026 1   # édition 2026, jour 1
```
