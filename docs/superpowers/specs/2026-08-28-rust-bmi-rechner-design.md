# Rust BMI Rechner Rebuild

Date: 2026-08-28

## Problem

Replace the German Java BMI CLI with a Rust program.

## Decision summary

- Chosen implementation: **dialoguer** interactive CLI (merged to `main`).
- Java removed (`src/Main.java` is gone).
- German copy and the same category labels.
- Height in centimeters (100–300).
- BMI computed as `kg * 10000 / cm²`, then rounded to two decimals before printing and categorizing.
- A full-screen terminal UI (e.g. ratatui) is a later follow-up, not part of this rebuild.

## Domain rules

### Formula

```
bmi_raw = weight_kg * 10000 / (height_cm * height_cm)
bmi = round(bmi_raw to 2 decimal places)
```

Print that rounded BMI. Categorize the rounded value so the number and the category cannot disagree.

### Ranges (inclusive)

| Input | Unit | Min | Max |
|---|---|---|---|
| Weight | kg | 40.0 | 500.0 |
| Height | cm | 100.0 | 300.0 |

Values outside a range are invalid.

### Categories (exact strings, exact boundaries)

Copied from the Java `getCategory` method:

| Condition | Label |
|---|---|
| `bmi < 16.0` | Starkes Untergewicht |
| `bmi <= 17.0` | Mäßiges Untergewicht |
| `bmi < 18.5` | Leichtes Untergewicht |
| `bmi < 25.0` | Normalgewicht |
| `bmi < 30.0` | Präadipositas |
| `bmi < 35.0` | Adipositas Grad I |
| `bmi < 40.0` | Adipositas Grad II |
| otherwise | Adipositas Grad III |

`16.0` and `17.0` are “Mäßiges Untergewicht”.

### Domain API

Pure functions in `src/bmi.rs`, no I/O:

```rust
pub const MIN_WEIGHT_KG: f64 = 40.0;
pub const MAX_WEIGHT_KG: f64 = 500.0;
pub const MIN_HEIGHT_CM: f64 = 100.0;
pub const MAX_HEIGHT_CM: f64 = 300.0;

pub fn calculate_bmi(weight_kg: f64, height_cm: f64) -> f64;
pub fn category(bmi: f64) -> &'static str;
pub fn validate_weight(kg: f64) -> Result<(), String>;
pub fn validate_height(cm: f64) -> Result<(), String>;
pub fn parse_number(input: &str) -> Result<f64, String>;
```

`parse_number` trims, replaces `,` with `.`, then parses `f64`. On failure it returns `Fehler: Bitte geben sie nur Zahlen ein.`

`calculate_bmi` assumes already-validated inputs. Validation error messages:

- Weight: `Fehler: Gewicht muss zwischen 40.00 und 500.00 kg liegen.`
- Height: `Fehler: Höhe muss zwischen 100.00 und 300.00 cm liegen.`

Non-finite numbers (NaN, ±∞) are invalid and use the same range messages.

## CLI

`dialoguer::Input` for weight and height. On parse or validation failure, print the matching error and **re-ask that field** until it is valid.

Header:

```
BMI Berechner
Dieses Programm berechnet den BMI (Body Mass Index)
Geben sie ihr Gewicht in Kilogramm an. Minimum 40 kg & Maximum 500 kg
Geben sie ihre Höhe in Centimeter an. Minimum 100 cm & Maximum 300 cm
-------------------
```

Prompts (dialoguer appends `: `):

- `Gewicht in Kilogrammen eingeben`
- `Höhe in Centimeter eingeben`

Success:

```
Der BMI ist: {bmi:.2}
Der BMI liegt in folgender Kategorie: {category}
```

Keep the original informal “sie” (not “Sie”).

## Project layout

```
Cargo.toml
src/main.rs      # dialoguer I/O
src/bmi.rs       # domain
README.md
.gitignore
```

Package and binary name: `bmi-rechner`. Edition 2021. Commit `Cargo.lock`.

## Tests

`cargo test` must cover:

- BMI example: 80 kg, 180 cm → printed `24.69`.
- Rounded category: 80.99 kg, 180 cm → `25.00` / Präadipositas.
- Category boundaries at 15.99, 16.0, 17.0, 17.01, 18.49, 18.5, 24.99, 25.0, 29.99, 30.0, 34.99, 35.0, 39.99, 40.0.
- Weight 39.99 invalid, 40.0 valid, 500.0 valid, 500.01 invalid.
- Height 99.99 invalid, 100.0 valid, 300.0 valid, 300.01 invalid.

## Out of scope

- std-only and clap CLI variants (discarded after comparison)
- Web or GUI
- Full-screen TUI (planned later)
- English locale
- Persistence or history
- Publishing to crates.io
