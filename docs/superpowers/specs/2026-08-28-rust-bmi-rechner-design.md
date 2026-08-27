# Rust BMI Rechner Rebuild

Date: 2026-08-28

## Problem

The repository is a small German Java CLI that computes BMI and prints a WHO-style category. Rebuild it in Rust as three complete replacements on separate branches so the author can compare approaches and keep one.

## Decision summary

- Replace Java; do not keep `src/Main.java` on the Rust branches.
- Keep German copy and the same category labels.
- Height is entered in centimeters (100–300), converted to meters internally.
- Three branches, each a full Cargo binary with the same domain module and a different I/O layer.

## Domain rules

These rules are identical on every branch.

### Formula

```
height_m = height_cm / 100.0
bmi = weight_kg / (height_m * height_m)
```

Print BMI with two decimal places.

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

`16.0` and `17.0` are “Mäßiges Untergewicht”. `17.0` is inclusive on that branch; anything above `17.0` and below `18.5` is “Leichtes Untergewicht”.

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

### Number parsing

Interactive and std input: trim whitespace, replace `,` with `.` so both `80.5` and `80,5` work, then parse as `f64`. Empty input is non-numeric. Clap flag values use clap’s `f64` parser (`.` only).

## Shared CLI copy

Header (all interactive flows):

```
BMI Berechner
Dieses Programm berechnet den BMI (Body Mass Index)
Geben sie ihr Gewicht in Kilogramm an. Minimum 40 kg & Maximum 500 kg
Geben sie ihre Höhe in Centimeter an. Minimum 100 cm & Maximum 300 cm
-------------------
```

Prompts:

- `Gewicht in Kilogrammen eingeben: `
- `Höhe in Centimeter eingeben: `

Success:

```
Der BMI ist: {bmi:.2}
Der BMI liegt in folgender Kategorie: {category}
```

Non-numeric input (std and clap interactive):

```
Fehler: Bitte geben sie nur Zahlen ein.
```

Keep the original informal “sie” (not “Sie”).

## Branch A — `rust/std-only`

Std-only Cargo binary. No dependencies beyond the Rust standard library.

Flow matches the Java program:

1. Print header.
2. Read weight, parse, validate. On failure, print the error and exit with status 1.
3. Read height, parse, validate. On failure, print the error and exit with status 1.
4. Print BMI and category. Exit 0.

No retry. `src/main.rs` owns stdin/stdout; `src/bmi.rs` owns logic.

## Branch B — `rust/clap`

Same domain module. Extra crate: `clap` with derive.

Flags (German, required as a pair or omitted as a pair):

- `--gewicht <kg>`
- `--groesse <cm>`

Behavior:

- Both flags present: no prompts. Validate, print result or error, exit.
- Neither flag present: same interactive flow as std-only (exit on invalid input).
- Only one flag present: print `Fehler: --gewicht und --groesse müssen zusammen angegeben werden.` and exit 1.

Invalid numeric flags use the same validation messages as the domain API. Non-numeric flag values are clap’s parse error (acceptable; do not reimplement clap’s parser).

## Branch C — `rust/dialoguer`

Same domain module. Extra crate: `dialoguer`.

Always interactive. `dialoguer::Input` for weight and height. On parse failure or failed validation, print the matching error and **re-ask that field** until it is valid, then print BMI and category.

This is the only variant that retries.

## Project layout (each branch)

```
Cargo.toml
src/main.rs      # I/O for that variant
src/bmi.rs       # shared domain (same code on every branch)
README.md
.gitignore       # Rust target/ plus existing IDE ignores
```

Remove `src/Main.java`. Package name: `bmi-rechner`. Edition 2021. Binary name: `bmi-rechner`. Commit `Cargo.lock` (this is an application, not a library).

## Tests

On every branch, `cargo test` must cover:

- BMI example: 80 kg, 180 cm → `24.6913…` (assert approximately 24.69).
- Category boundaries at 15.99, 16.0, 17.0, 17.01, 18.49, 18.5, 24.99, 25.0, 29.99, 30.0, 34.99, 35.0, 39.99, 40.0.
- Weight 39.99 invalid, 40.0 valid, 500.0 valid, 500.01 invalid.
- Height 99.99 invalid, 100.0 valid, 300.0 valid, 300.01 invalid.

No requirement for automated stdin integration tests.

## Out of scope

- Keeping Java sources on the Rust branches
- Web, TUI, or GUI
- English locale
- Persistence or history
- Changing category labels or BMI formula
- Publishing to crates.io
