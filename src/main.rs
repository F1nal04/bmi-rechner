mod bmi;
mod ui;

use console::{style, Style};
use dialoguer::theme::ColorfulTheme;
use dialoguer::{Input, Select};

fn measurement_theme() -> ColorfulTheme {
    let mut theme = ColorfulTheme::default();
    let brass = Style::new().for_stderr().color256(180);
    let dim = Style::new().for_stderr().color256(245);
    let ok = Style::new().for_stderr().color256(71);
    let bad = Style::new().for_stderr().color256(160);

    theme.prompt_prefix = brass.apply_to("│".to_string());
    theme.prompt_suffix = dim.apply_to("›".to_string());
    theme.success_prefix = ok.apply_to("│".to_string());
    theme.success_suffix = dim.apply_to("·".to_string());
    theme.error_prefix = bad.apply_to("│".to_string());
    theme.values_style = Style::new().for_stderr().color256(71);
    theme.prompt_style = Style::new().for_stderr().bold();
    theme.error_style = Style::new().for_stderr().color256(160);
    theme
}

fn prompt_number(
    theme: &ColorfulTheme,
    prompt: &str,
    validate: fn(f64) -> Result<(), String>,
) -> f64 {
    let raw: String = Input::with_theme(theme)
        .with_prompt(prompt)
        .validate_with(move |input: &String| -> Result<(), String> {
            bmi::parse_number(input).and_then(validate)
        })
        .interact_text()
        .expect("Eingabe konnte nicht gelesen werden");
    bmi::parse_number(&raw).expect("bereits validiert")
}

fn main() {
    let theme = measurement_theme();
    ui::print_header();
    println!(
        "  {}",
        style("Gewicht  40–500 kg · Größe  100–300 cm").color256(245)
    );
    println!();

    loop {
        let weight = prompt_number(&theme, "Gewicht (kg)", bmi::validate_weight);
        let height = prompt_number(&theme, "Größe (cm)", bmi::validate_height);
        let bmi_value = bmi::calculate_bmi(weight, height);
        ui::print_result(bmi_value, height, bmi::category(bmi_value));

        let selection = Select::with_theme(&theme)
            .with_prompt(ui::AFTER_CALCULATION_PROMPT)
            .items(ui::AFTER_CALCULATION_OPTIONS)
            .default(0)
            .interact()
            .expect("Auswahl konnte nicht gelesen werden");

        if !ui::wants_new_calculation(selection) {
            break;
        }
        println!();
    }
}
