pub const MIN_WEIGHT_KG: f64 = 40.0;
pub const MAX_WEIGHT_KG: f64 = 500.0;
pub const MIN_HEIGHT_CM: f64 = 100.0;
pub const MAX_HEIGHT_CM: f64 = 300.0;

pub fn calculate_bmi(weight_kg: f64, height_cm: f64) -> f64 {
    let raw = weight_kg * 10_000.0 / (height_cm * height_cm);
    (raw * 100.0).round() / 100.0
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
        assert_eq!(format!("{:.2}", bmi), "24.69");
    }

    #[test]
    fn rounded_value_is_used_for_category() {
        // 80.99 kg at 180 cm is ~24.997 unrounded (Normalgewicht)
        // and 25.00 after rounding to two decimals (Präadipositas).
        let bmi = calculate_bmi(80.99, 180.0);
        assert_eq!(format!("{:.2}", bmi), "25.00");
        assert_eq!(category(bmi), "Präadipositas");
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
