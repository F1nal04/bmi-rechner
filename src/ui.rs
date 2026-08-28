use console::style;

pub const SCALE_WIDTH: usize = 49;
const SCALE_MIN: f64 = 16.0;
const SCALE_MAX: f64 = 40.0;

pub fn scale_index(bmi: f64, width: usize) -> usize {
    if width == 0 {
        return 0;
    }
    let t = ((bmi - SCALE_MIN) / (SCALE_MAX - SCALE_MIN)).clamp(0.0, 1.0);
    ((t * (width - 1) as f64).round() as usize).min(width - 1)
}

pub fn tick_line(width: usize) -> String {
    let mut chars = vec!['─'; width];
    for mark in [16.0, 18.5, 25.0, 30.0, 35.0, 40.0] {
        chars[scale_index(mark, width)] = '┼';
    }
    chars.into_iter().collect()
}

pub fn pointer_line(bmi: f64, width: usize) -> String {
    let mut chars = vec![' '; width];
    chars[scale_index(bmi, width)] = '▲';
    chars.into_iter().collect()
}

pub fn label_line(width: usize) -> String {
    let mut chars = vec![' '; width];
    place(&mut chars, "16", 0);
    let mid = scale_index(25.0, width).saturating_sub(1);
    place(&mut chars, "25", mid);
    place(&mut chars, "40", width.saturating_sub(2));
    chars.into_iter().collect()
}

fn place(buf: &mut [char], text: &str, at: usize) {
    for (offset, ch) in text.chars().enumerate() {
        if let Some(cell) = buf.get_mut(at + offset) {
            *cell = ch;
        }
    }
}

pub fn category_color(bmi: f64) -> u8 {
    if bmi < 18.5 {
        67
    } else if bmi < 25.0 {
        71
    } else if bmi < 30.0 {
        178
    } else if bmi < 35.0 {
        208
    } else if bmi < 40.0 {
        202
    } else {
        160
    }
}

pub const AFTER_CALCULATION_PROMPT: &str = "Was möchten Sie tun?";
pub const AFTER_CALCULATION_OPTIONS: &[&str] = &["Neue Berechnung", "Beenden"];

pub fn wants_new_calculation(selection: usize) -> bool {
    selection == 0
}

pub fn print_header() {
    println!();
    println!("  {}", style("Körpermaß").color256(245));
    println!("  {}", style("BMI-Rechner").bold());
    println!();
}

pub fn print_result(bmi: f64, height_cm: f64, category: &str) {
    let color = category_color(bmi);
    let ticks = style(tick_line(SCALE_WIDTH)).color256(245);
    let pointer = style(pointer_line(bmi, SCALE_WIDTH)).color256(color).bold();
    let labels = style(label_line(SCALE_WIDTH)).color256(245);
    let value = style(format!("{bmi:.2}")).color256(color).bold();
    let name = style(category).color256(color);
    let (bottom, middle, top) = crate::bmi::category_weights(bmi, height_cm);
    let hint = style("Gewicht in dieser Kategorie").color256(245);
    let range = style(format!(
        "unten {bottom:.2} kg   mitte {middle:.2} kg   oben {top:.2} kg"
    ))
    .color256(245);

    println!();
    println!("  {labels}");
    println!("  {ticks}");
    println!("  {pointer}");
    println!();
    println!("  {value}");
    println!("  {name}");
    println!();
    println!("  {hint}");
    println!("  {range}");
    println!();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scale_ends_and_midpoint() {
        assert_eq!(scale_index(16.0, 25), 0);
        assert_eq!(scale_index(40.0, 25), 24);
        assert_eq!(scale_index(28.0, 25), 12);
    }

    #[test]
    fn scale_clamps_outside_who_range() {
        assert_eq!(scale_index(10.0, 25), 0);
        assert_eq!(scale_index(50.0, 25), 24);
    }

    #[test]
    fn pointer_sits_on_the_index() {
        let line = pointer_line(28.0, 25);
        assert_eq!(line.chars().filter(|c| *c == '▲').count(), 1);
        assert_eq!(line.chars().nth(12), Some('▲'));
    }

    #[test]
    fn ticks_mark_who_cutoffs() {
        let line = tick_line(31);
        assert_eq!(line.chars().nth(scale_index(16.0, 31)), Some('┼'));
        assert_eq!(line.chars().nth(scale_index(25.0, 31)), Some('┼'));
        assert_eq!(line.chars().nth(scale_index(40.0, 31)), Some('┼'));
    }

    #[test]
    fn continue_choice_matches_option_order() {
        assert_eq!(AFTER_CALCULATION_OPTIONS[0], "Neue Berechnung");
        assert_eq!(AFTER_CALCULATION_OPTIONS[1], "Beenden");
        assert!(wants_new_calculation(0));
        assert!(!wants_new_calculation(1));
    }
}
