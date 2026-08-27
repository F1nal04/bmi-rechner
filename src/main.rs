mod bmi;

use dialoguer::Input;

fn prompt_until<F>(prompt: &str, validate: F) -> f64
where
    F: Fn(f64) -> Result<(), String>,
{
    loop {
        let raw: String = Input::new()
            .with_prompt(prompt)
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
