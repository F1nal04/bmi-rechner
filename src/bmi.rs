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

fn round2(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

pub fn weight_for_bmi(bmi: f64, height_cm: f64) -> f64 {
    round2(bmi * height_cm * height_cm / 10_000.0)
}

fn category_bmi_bounds(bmi: f64) -> (f64, f64) {
    if bmi < 16.0 {
        (f64::NEG_INFINITY, 15.99)
    } else if bmi <= 17.0 {
        (16.0, 17.0)
    } else if bmi < 18.5 {
        (17.01, 18.49)
    } else if bmi < 25.0 {
        (18.5, 24.99)
    } else if bmi < 30.0 {
        (25.0, 29.99)
    } else if bmi < 35.0 {
        (30.0, 34.99)
    } else if bmi < 40.0 {
        (35.0, 39.99)
    } else {
        (40.0, f64::INFINITY)
    }
}

/// Weight at the bottom, middle, and top BMI of the current category,
/// clamped to the allowed weight range for this height.
pub fn category_weights(bmi: f64, height_cm: f64) -> (f64, f64, f64) {
    let (mut low_bmi, mut high_bmi) = category_bmi_bounds(bmi);
    let min_bmi = calculate_bmi(MIN_WEIGHT_KG, height_cm);
    let max_bmi = calculate_bmi(MAX_WEIGHT_KG, height_cm);

    if !low_bmi.is_finite() {
        low_bmi = min_bmi;
    }
    if !high_bmi.is_finite() {
        high_bmi = max_bmi;
    }
    low_bmi = low_bmi.clamp(min_bmi, max_bmi);
    high_bmi = high_bmi.clamp(min_bmi, max_bmi);
    if low_bmi > high_bmi {
        std::mem::swap(&mut low_bmi, &mut high_bmi);
    }

    let middle_bmi = (low_bmi + high_bmi) / 2.0;
    (
        weight_for_bmi(low_bmi, height_cm).clamp(MIN_WEIGHT_KG, MAX_WEIGHT_KG),
        weight_for_bmi(middle_bmi, height_cm).clamp(MIN_WEIGHT_KG, MAX_WEIGHT_KG),
        weight_for_bmi(high_bmi, height_cm).clamp(MIN_WEIGHT_KG, MAX_WEIGHT_KG),
    )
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

    #[test]
    fn weight_for_bmi_inverts_80kg_180cm() {
        assert_eq!(format!("{:.2}", weight_for_bmi(24.69, 180.0)), "80.00");
    }

    #[test]
    fn normalgewicht_weights_at_180cm() {
        let (bottom, middle, top) = category_weights(24.69, 180.0);
        assert_eq!(category(24.69), "Normalgewicht");
        assert_eq!(format!("{:.2}", bottom), "59.94");
        assert_eq!(format!("{:.2}", middle), "70.45");
        assert_eq!(format!("{:.2}", top), "80.97");
        assert_eq!(category(calculate_bmi(bottom, 180.0)), "Normalgewicht");
        assert_eq!(category(calculate_bmi(top, 180.0)), "Normalgewicht");
    }

    #[test]
    fn maessiges_untergewicht_weights_at_180cm() {
        let (bottom, _middle, top) = category_weights(16.5, 180.0);
        assert_eq!(format!("{:.2}", bottom), "51.84");
        assert_eq!(format!("{:.2}", top), "55.08");
    }

    #[test]
    fn adipositas_iii_top_is_max_weight() {
        let (_bottom, _middle, top) = category_weights(42.0, 180.0);
        assert_eq!(top, MAX_WEIGHT_KG);
    }
}
