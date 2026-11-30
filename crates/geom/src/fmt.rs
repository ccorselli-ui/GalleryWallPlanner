//! Number formatting the way a tape measure reads.

pub const CM: f64 = 2.54;

/// Round to the nearest 1/16 inch and split into whole and fraction parts.
pub fn frac16(v: f64) -> (String, String) {
    let neg = v < 0.0;
    let sixteenths = (v.abs() * 16.0).round() as i64;
    let whole = sixteenths / 16;
    let mut num = sixteenths % 16;
    let mut den = 16;
    while num != 0 && num % 2 == 0 {
        num /= 2;
        den /= 2;
    }
    let w = if neg && (whole != 0 || num != 0) { format!("-{whole}") } else { whole.to_string() };
    let f = if num == 0 { String::new() } else { format!("{num}/{den}") };
    (w, f)
}

/// One decimal place, without a trailing `.0`.
pub fn dec1(v: f64) -> String {
    let r = (v * 10.0).round() / 10.0;
    let r = if r == 0.0 { 0.0 } else { r };
    if (r - r.round()).abs() < 1e-9 {
        format!("{}", r.round() as i64)
    } else {
        format!("{:.1}", r)
    }
}

/// Up to two decimals, without trailing zeros.
pub fn dec2(v: f64) -> String {
    let s = format!("{:.2}", (v * 100.0).round() / 100.0);
    let s = s.trim_end_matches('0').trim_end_matches('.').to_string();
    if s == "-0" { "0".into() } else { s }
}

/// A length given in inches, written for display (plain text).
pub fn len_text(inches: f64, cm: bool) -> String {
    if cm {
        format!("{} cm", dec1(inches * CM))
    } else {
        let (w, f) = frac16(inches);
        if f.is_empty() { format!("{w} in") } else { format!("{w} {f} in") }
    }
}

/// A length given in inches, as a big condensed number with a small unit.
pub fn len_html(inches: f64, cm: bool) -> String {
    if cm {
        format!("<span class=\"q\"><b>{}</b> <i>cm</i></span>", dec1(inches * CM))
    } else {
        let (w, f) = frac16(inches);
        if f.is_empty() {
            format!("<span class=\"q\"><b>{w}</b> <i>in</i></span>")
        } else {
            format!("<span class=\"q\"><b>{w}</b> <small>{f}</small> <i>in</i></span>")
        }
    }
}

/// A length shown with one decimal (staircase tool style).
pub fn len_dec_html(inches: f64, cm: bool) -> String {
    let (v, u) = if cm { (inches * CM, "cm") } else { (inches, "in") };
    format!("<span class=\"q\"><b>{}</b> <i>{u}</i></span>", dec1(v))
}

/// Value of an input field in the display unit.
pub fn input_val(inches: f64, cm: bool) -> String {
    if cm { dec1(inches * CM) } else { dec2(inches) }
}

/// Unit word used in labels.
pub fn unit_word(cm: bool) -> &'static str {
    if cm { "cm" } else { "in" }
}

/// Convert a value typed in the display unit to inches.
pub fn to_in(v: f64, cm: bool) -> f64 {
    if cm { v / CM } else { v }
}
