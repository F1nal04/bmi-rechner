# Rust BMI Rechner Implementation Plan

> **Status (2026-08-28):** Done. `rust/dialoguer` was chosen and merged to `main`, including centimeter BMI rounding. `rust/std-only` and `rust/clap` were discarded.

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace the Java BMI CLI with three Rust Cargo binaries on branches `rust/std-only`, `rust/clap`, and `rust/dialoguer`, sharing the same domain module so the author can compare and keep one.

**Architecture:** Each branch is a complete replacement of Java. `src/bmi.rs` is pure (parse, validate, calculate, categorize). `src/main.rs` is the only file that differs: stdin/stdout, clap flags, or dialoguer retries.

**Tech Stack:** Rust 1.85 / edition 2021, Cargo, `clap` 4 (derive) on `rust/clap`, `dialoguer` 0.11 on `rust/dialoguer`. No other crates.

## Global Constraints

- Package and binary name: `bmi-rechner`. Edition 2021. Commit `Cargo.lock`.
- Remove `src/Main.java` on every Rust branch.
- German copy and informal “sie” (not “Sie”) — exact strings from the spec.
- Height in centimeters (100.0–300.0 inclusive); `height_m = height_cm / 100.0`; `bmi = weight_kg / (height_m * height_m)`.
- Weight 40.0–500.0 kg inclusive.
- Category boundaries and labels copied from Java `getCategory` (16.0 and 17.0 are “Mäßiges Untergewicht”).
- `parse_number`: trim, replace `,` with `.`, parse `f64`; reject non-finite; error `Fehler: Bitte geben sie nur Zahlen ein.`
- Validation errors: `Fehler: Gewicht muss zwischen 40.00 und 500.00 kg liegen.` and `Fehler: Höhe muss zwischen 100.00 und 300.00 cm liegen.`
- Success print: `Der BMI ist: {bmi:.2}` then `Der BMI liegt in folgender Kategorie: {category}`.
- Do not keep Java sources. Do not add web/TUI/English/persistence.
- Work on feature branches, never commit implementation to `main`.
- TDD: no production code before a failing test.

## File map

Created on every branch:

- `Cargo.toml` — package `bmi-rechner`
- `src/bmi.rs` — domain API (identical on all three)
- `src/main.rs` — variant I/O
- `README.md` — Rust usage
- `.gitignore` — existing IDE ignores plus `/target/`

Deleted on every branch: `src/Main.java`

## Shared domain (`src/bmi.rs`)

Use this exact file on every branch.

```rust
pub const MIN_WEIGHT_KG: f64 = 40.0;
pub const MAX_WEIGHT_KG: f64 = 500.0;
pub const MIN_HEIGHT_CM: f64 = 100.0;
pub const MAX_HEIGHT_CM: f64 = 300.0;

pub fn calculate_bmi(weight_kg: f64, height_cm: f64) -> f64 {
    let height_m = height_cm / 100.0;
    weight_kg / (height_m * height_m)
}

pub fn category(bmi: f64) -> &'static str {
    if bmi < 16.0 {
        "Starkes Untergewicht"
    } else if bmi <= 17.0 {
        "Mäßiges Untergewicht"
    } else if bmi < 18.5 {
        "Leichtes Untergewicht"
    } else if bmi < 25.0 {
        "Normalgewicht"
    } else if bmi < 30.0 {
        "Präadipositas"
    } else if bmi < 35.0 {
        "Adipositas Grad I"
    } else if bmi < 40.0 {
        "Adipositas Grad II"
    } else {
        "Adipositas Grad III"
    }
}

fn in_range(value: f64, min: f64, max: f64) -> bool {
    value.is_finite() && (min..=max).contains(&value)
}

pub fn validate_weight(kg: f64) -> Result<(), String> {
    if in_range(kg, MIN_WEIGHT_KG, MAX_WEIGHT_KG) {
        Ok(())
    } else {
        Err(format!(
            "Fehler: Gewicht muss zwischen {:.2} und {:.2} kg liegen.",
            MIN_WEIGHT_KG, MAX_WEIGHT_KG
        ))
    }
}

pub fn validate_height(cm: f64) -> Result<(), String> {
    if in_range(cm, MIN_HEIGHT_CM, MAX_HEIGHT_CM) {
        Ok(())
    } else {
        Err(format!(
            "Fehler: Höhe muss zwischen {:.2} und {:.2} cm liegen.",
            MIN_HEIGHT_CM, MAX_HEIGHT_CM
        ))
    }
}

pub fn parse_number(input: &str) -> Result<f64, String> {
    let normalized = input.trim().replace(',', ".");
    match normalized.parse::<f64>() {
        Ok(value) if value.is_finite() => Ok(value),
        _ => Err("Fehler: Bitte geben sie nur Zahlen ein.".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bmi_80kg_180cm() {
        let bmi = calculate_bmi(80.0, 180.0);
        assert!((bmi - 24.691358024691358).abs() < 1e-9);
        assert!((format!("{:.2}", bmi).parse::<f64>().unwrap() - 24.69).abs() < f64::EPSILON);
    }

    #[test]
    fn categories_at_boundaries() {
        let cases = [
            (15.99, "Starkes Untergewicht"),
            (16.0, "Mäßiges Untergewicht"),
            (17.0, "Mäßiges Untergewicht"),
            (17.01, "Leichtes Untergewicht"),
            (18.49, "Leichtes Untergewicht"),
            (18.5, "Normalgewicht"),
            (24.99, "Normalgewicht"),
            (25.0, "Präadipositas"),
            (29.99, "Präadipositas"),
            (30.0, "Adipositas Grad I"),
            (34.99, "Adipositas Grad I"),
            (35.0, "Adipositas Grad II"),
            (39.99, "Adipositas Grad II"),
            (40.0, "Adipositas Grad III"),
        ];
        for (bmi, label) in cases {
            assert_eq!(category(bmi), label, "bmi {bmi}");
        }
    }

    #[test]
    fn weight_range() {
        assert!(validate_weight(39.99).is_err());
        assert!(validate_weight(40.0).is_ok());
        assert!(validate_weight(500.0).is_ok());
        assert!(validate_weight(500.01).is_err());
        assert_eq!(
            validate_weight(0.0).unwrap_err(),
            "Fehler: Gewicht muss zwischen 40.00 und 500.00 kg liegen."
        );
    }

    #[test]
    fn height_range() {
        assert!(validate_height(99.99).is_err());
        assert!(validate_height(100.0).is_ok());
        assert!(validate_height(300.0).is_ok());
        assert!(validate_height(300.01).is_err());
        assert_eq!(
            validate_height(0.0).unwrap_err(),
            "Fehler: Höhe muss zwischen 100.00 und 300.00 cm liegen."
        );
    }

    #[test]
    fn parse_number_accepts_comma_and_dot() {
        assert_eq!(parse_number(" 80,5 ").unwrap(), 80.5);
        assert_eq!(parse_number("80.5").unwrap(), 80.5);
        assert_eq!(
            parse_number("abc").unwrap_err(),
            "Fehler: Bitte geben sie nur Zahlen ein."
        );
        assert!(parse_number("").is_err());
        assert!(parse_number("nan").is_err());
        assert!(parse_number("inf").is_err());
    }
}
```

## Shared `.gitignore` addition

Keep the existing IDE/OS ignores. Add:

```
/target/
```

Do not ignore `Cargo.lock`.

## Shared README body

Adapt only the **Verwendung** section per branch (see each task). Shared top:

```markdown
# BMI Rechner

Ein einfacher Body-Mass-Index (BMI) Rechner in Rust.

## Beschreibung

Dieses Programm berechnet den Body-Mass-Index (BMI) basierend auf der Eingabe von Gewicht und Körpergröße.

## Funktionen

- Berechnung des BMI basierend auf Gewicht (kg) und Größe (cm)
- Validierung der Eingabewerte (Gewicht: 40–500 kg, Größe: 100–300 cm)
- Kategorisierung des BMI-Werts nach denselben Grenzen wie die ursprüngliche Java-Version
- Fehlerbehandlung für ungültige Eingaben

## Anforderungen

- Rust 1.85+ (Cargo)
```

---

### Task 1: `rust/std-only` domain module

**Files:**
- Create: `Cargo.toml`, `src/bmi.rs`, `src/main.rs` (stub)
- Delete: `src/Main.java`
- Modify: `.gitignore`

**Interfaces:**
- Consumes: nothing
- Produces: the Shared domain API in `src/bmi.rs`

- [ ] **Step 1: Create branch and Cargo package from `main`**

```bash
git checkout main
git checkout -b rust/std-only
rm -f src/Main.java
cargo init --name bmi-rechner --vcs none
```

Edit `Cargo.toml` so it contains:

```toml
[package]
name = "bmi-rechner"
version = "0.1.0"
edition = "2021"

[dependencies]
```

Append `/target/` to `.gitignore` if missing.

- [ ] **Step 2: Write the failing tests**

Write `src/bmi.rs` with **only** the `#[cfg(test)] mod tests { ... }` block from Shared domain (the test module, including `use super::*;`). Do not add the production functions yet. Add `mod bmi;` to `src/main.rs` and leave `fn main() {}`.

- [ ] **Step 3: Run tests to verify they fail**

Run: `cargo test`

Expected: FAIL compiling (`calculate_bmi`, `category`, `validate_weight`, `validate_height`, `parse_number` not found).

- [ ] **Step 4: Write the production functions**

Replace `src/bmi.rs` with the full Shared domain file (functions + tests).

- [ ] **Step 5: Run tests to verify they pass**

Run: `cargo test`

Expected: PASS, 5 tests.

- [ ] **Step 6: Commit**

```bash
git add Cargo.toml Cargo.lock src/bmi.rs src/main.rs .gitignore
git rm -f src/Main.java
git commit -m "$(cat <<'EOF'
Add BMI domain module.

EOF
)"
```

---

### Task 2: `rust/std-only` interactive CLI

**Files:**
- Modify: `src/main.rs`
- Modify: `README.md`

**Interfaces:**
- Consumes: `bmi::parse_number`, `bmi::validate_weight`, `bmi::validate_height`, `bmi::calculate_bmi`, `bmi::category`
- Produces: stdin/stdout CLI that exits 1 on first invalid input (no retry)

- [ ] **Step 1: Implement `src/main.rs`**

```rust
mod bmi;

use std::io::{self, Write};
use std::process::ExitCode;

fn read_line(prompt: &str) -> Result<String, io::Error> {
    print!("{prompt}");
    io::stdout().flush()?;
    let mut line = String::new();
    io::stdin().read_line(&mut line)?;
    Ok(line)
}

fn fail(message: &str) -> ExitCode {
    println!("{message}");
    ExitCode::from(1)
}

fn main() -> ExitCode {
    println!("BMI Berechner");
    println!("Dieses Programm berechnet den BMI (Body Mass Index)");
    println!("Geben sie ihr Gewicht in Kilogramm an. Minimum 40 kg & Maximum 500 kg");
    println!("Geben sie ihre Höhe in Centimeter an. Minimum 100 cm & Maximum 300 cm");
    println!("-------------------");

    let weight_line = match read_line("Gewicht in Kilogrammen eingeben: ") {
        Ok(line) => line,
        Err(error) => return fail(&format!("Fehler: {error}")),
    };
    let weight = match bmi::parse_number(&weight_line) {
        Ok(value) => value,
        Err(error) => return fail(&error),
    };
    if let Err(error) = bmi::validate_weight(weight) {
        return fail(&error);
    }

    let height_line = match read_line("Höhe in Centimeter eingeben: ") {
        Ok(line) => line,
        Err(error) => return fail(&format!("Fehler: {error}")),
    };
    let height = match bmi::parse_number(&height_line) {
        Ok(value) => value,
        Err(error) => return fail(&error),
    };
    if let Err(error) = bmi::validate_height(height) {
        return fail(&error);
    }

    let bmi_value = bmi::calculate_bmi(weight, height);
    println!("Der BMI ist: {:.2}", bmi_value);
    println!(
        "Der BMI liegt in folgender Kategorie: {}",
        bmi::category(bmi_value)
    );
    ExitCode::SUCCESS
}
```

- [ ] **Step 2: Smoke-test with piped input**

Run:

```bash
printf '80\n180\n' | cargo run
```

Expected stdout includes `Der BMI ist: 24.69` and `Normalgewicht`. Exit 0.

Run:

```bash
printf '10\n180\n' | cargo run
```

Expected: weight error, exit 1.

Run: `cargo test`

Expected: PASS.

- [ ] **Step 3: Write README Verwendung**

```markdown
## Verwendung

```bash
cargo run
```

Folgen Sie den Anweisungen:

- Gewicht in Kilogramm (40–500)
- Größe in Centimeter (100–300)

Das Programm beendet sich bei der ersten ungültigen Eingabe.
```

- [ ] **Step 4: Commit**

```bash
git add src/main.rs README.md
git commit -m "$(cat <<'EOF'
Add std-only interactive BMI CLI.

EOF
)"
```

---

### Task 3: `rust/clap` flags plus interactive fallback

**Files:**
- Create on new branch from `main`: same Cargo scaffold, Shared domain `src/bmi.rs`, clap `src/main.rs`
- Delete: `src/Main.java`

**Interfaces:**
- Consumes: same domain API as Task 2
- Produces: `--gewicht` / `--groesse` pair, or interactive flow identical to Task 2 if both omitted

- [ ] **Step 1: Create branch from `main` and scaffold**

```bash
git checkout main
git checkout -b rust/clap
rm -f src/Main.java
cargo init --name bmi-rechner --vcs none
```

Write Shared domain to `src/bmi.rs`. Add `/target/` to `.gitignore`. Add dependency:

```bash
cargo add clap --features derive
```

`Cargo.toml` must keep `edition = "2021"` and package name `bmi-rechner`.

- [ ] **Step 2: Run domain tests**

Run: `cargo test`

Expected: PASS (5 tests) with a stub `fn main() {}` plus `mod bmi;`.

- [ ] **Step 3: Implement clap `src/main.rs`**

```rust
mod bmi;

use clap::Parser;
use std::io::{self, Write};
use std::process::ExitCode;

#[derive(Parser)]
#[command(name = "bmi-rechner", about = "BMI Berechner")]
struct Args {
    /// Gewicht in Kilogramm
    #[arg(long)]
    gewicht: Option<f64>,

    /// Größe in Centimeter
    #[arg(long)]
    groesse: Option<f64>,
}

fn read_line(prompt: &str) -> Result<String, io::Error> {
    print!("{prompt}");
    io::stdout().flush()?;
    let mut line = String::new();
    io::stdin().read_line(&mut line)?;
    Ok(line)
}

fn fail(message: &str) -> ExitCode {
    println!("{message}");
    ExitCode::from(1)
}

fn print_header() {
    println!("BMI Berechner");
    println!("Dieses Programm berechnet den BMI (Body Mass Index)");
    println!("Geben sie ihr Gewicht in Kilogramm an. Minimum 40 kg & Maximum 500 kg");
    println!("Geben sie ihre Höhe in Centimeter an. Minimum 100 cm & Maximum 300 cm");
    println!("-------------------");
}

fn print_result(weight: f64, height: f64) {
    let bmi_value = bmi::calculate_bmi(weight, height);
    println!("Der BMI ist: {:.2}", bmi_value);
    println!(
        "Der BMI liegt in folgender Kategorie: {}",
        bmi::category(bmi_value)
    );
}

fn interactive() -> ExitCode {
    print_header();

    let weight_line = match read_line("Gewicht in Kilogrammen eingeben: ") {
        Ok(line) => line,
        Err(error) => return fail(&format!("Fehler: {error}")),
    };
    let weight = match bmi::parse_number(&weight_line) {
        Ok(value) => value,
        Err(error) => return fail(&error),
    };
    if let Err(error) = bmi::validate_weight(weight) {
        return fail(&error);
    }

    let height_line = match read_line("Höhe in Centimeter eingeben: ") {
        Ok(line) => line,
        Err(error) => return fail(&format!("Fehler: {error}")),
    };
    let height = match bmi::parse_number(&height_line) {
        Ok(value) => value,
        Err(error) => return fail(&error),
    };
    if let Err(error) = bmi::validate_height(height) {
        return fail(&error);
    }

    print_result(weight, height);
    ExitCode::SUCCESS
}

fn from_flags(weight: f64, height: f64) -> ExitCode {
    if let Err(error) = bmi::validate_weight(weight) {
        return fail(&error);
    }
    if let Err(error) = bmi::validate_height(height) {
        return fail(&error);
    }
    print_result(weight, height);
    ExitCode::SUCCESS
}

fn main() -> ExitCode {
    let args = Args::parse();
    match (args.gewicht, args.groesse) {
        (Some(weight), Some(height)) => from_flags(weight, height),
        (None, None) => interactive(),
        _ => fail("Fehler: --gewicht und --groesse müssen zusammen angegeben werden."),
    }
}
```

- [ ] **Step 4: Smoke-test flags and interactive**

```bash
cargo run -- --gewicht 80 --groesse 180
```

Expected: `Der BMI ist: 24.69` and `Normalgewicht`. Exit 0.

```bash
cargo run -- --gewicht 80
```

Expected: pair error, exit 1.

```bash
printf '80\n180\n' | cargo run
```

Expected: same success as std-only.

```bash
cargo test
```

Expected: PASS.

- [ ] **Step 5: README Verwendung**

```markdown
## Verwendung

Direkt:

```bash
cargo run -- --gewicht 80 --groesse 180
```

Interaktiv (beide Flags weglassen):

```bash
cargo run
```

`--gewicht` und `--groesse` müssen zusammen angegeben werden.
```

- [ ] **Step 6: Commit**

```bash
git add Cargo.toml Cargo.lock src/bmi.rs src/main.rs README.md .gitignore
git rm -f src/Main.java
git commit -m "$(cat <<'EOF'
Add clap BMI CLI with flag and interactive modes.

EOF
)"
```

---

### Task 4: `rust/dialoguer` retrying prompts

**Files:**
- Create on new branch from `main`: Cargo scaffold, Shared domain, dialoguer `src/main.rs`
- Delete: `src/Main.java`

**Interfaces:**
- Consumes: same domain API
- Produces: dialoguer prompts that re-ask the current field until parse and validation succeed

- [ ] **Step 1: Create branch from `main` and scaffold**

```bash
git checkout main
git checkout -b rust/dialoguer
rm -f src/Main.java
cargo init --name bmi-rechner --vcs none
```

Write Shared domain to `src/bmi.rs`. Add `/target/` to `.gitignore`.

```bash
cargo add dialoguer
```

Keep `edition = "2021"` and package name `bmi-rechner`.

- [ ] **Step 2: Run domain tests**

Run: `cargo test`

Expected: PASS (5 tests).

- [ ] **Step 3: Implement dialoguer `src/main.rs`**

```rust
mod bmi;

use dialoguer::Input;

fn prompt_until<F>(prompt: &str, validate: F) -> f64
where
    F: Fn(f64) -> Result<(), String>,
{
    loop {
        let raw: String = Input::new()
            .with_prompt(prompt.trim_end_matches(": ").trim_end_matches(':'))
            .interact_text()
            .expect("Eingabe konnte nicht gelesen werden");
        match bmi::parse_number(&raw).and_then(|value| validate(value).map(|()| value)) {
            Ok(value) => return value,
            Err(error) => println!("{error}"),
        }
    }
}

fn main() {
    println!("BMI Berechner");
    println!("Dieses Programm berechnet den BMI (Body Mass Index)");
    println!("Geben sie ihr Gewicht in Kilogramm an. Minimum 40 kg & Maximum 500 kg");
    println!("Geben sie ihre Höhe in Centimeter an. Minimum 100 cm & Maximum 300 cm");
    println!("-------------------");

    let weight = prompt_until("Gewicht in Kilogrammen eingeben", bmi::validate_weight);
    let height = prompt_until("Höhe in Centimeter eingeben", bmi::validate_height);
    let bmi_value = bmi::calculate_bmi(weight, height);
    println!("Der BMI ist: {:.2}", bmi_value);
    println!(
        "Der BMI liegt in folgender Kategorie: {}",
        bmi::category(bmi_value)
    );
}
```

Dialoguer appends `: ` to `with_prompt`. Pass the prompt **without** the trailing `: ` so the on-screen text matches `Gewicht in Kilogrammen eingeben: `.

- [ ] **Step 4: Run tests and a build**

Run: `cargo test && cargo build`

Expected: PASS / SUCCESS.

Manual check if a TTY is available: invalid weight should reprint the weight prompt, not exit.

- [ ] **Step 5: README Verwendung**

```markdown
## Verwendung

```bash
cargo run
```

Ungültige Eingaben werden abgelehnt und das aktuelle Feld wird erneut abgefragt.
```

- [ ] **Step 6: Commit**

```bash
git add Cargo.toml Cargo.lock src/bmi.rs src/main.rs README.md .gitignore
git rm -f src/Main.java
git commit -m "$(cat <<'EOF'
Add dialoguer BMI CLI with retrying prompts.

EOF
)"
```

---

## Self-review

- Spec coverage: std-only, clap pair/interactive/one-flag, dialoguer retry, cm height, categories, tests, Java removal, German copy — each has a task.
- No TBD/TODO. Domain code is verbatim in Shared domain, not “similar to Task N”.
- Types match the spec API: `calculate_bmi`, `category`, `validate_weight`, `validate_height`, `parse_number`.
