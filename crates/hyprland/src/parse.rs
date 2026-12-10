//! Reading values from `hyprctl -j getoption <name>`.
//!
//! The exact JSON shape differs between option types and versions, so these
//! functions accept every shape we know of and return `None` otherwise.
//! The caller then falls back to a default.

use serde_json::Value;
use settings_core::Rgb;

/// First word of a `custom`/`str` value, e.g. `"5 5 5 5"` gives `"5"`.
fn first_token(v: &Value) -> Option<&str> {
    ["custom", "str"]
        .iter()
        .find_map(|k| v.get(*k).and_then(Value::as_str))
        .and_then(|s| s.split_whitespace().next())
}

/// Integer options (`int`) and CSS-gap options (`custom`: `"5 5 5 5"`).
pub fn int_option(json: &str) -> Option<u32> {
    let v: Value = serde_json::from_str(json).ok()?;
    let n = if let Some(i) = v.get("int").and_then(Value::as_i64) {
        i
    } else if let Some(f) = v.get("float").and_then(Value::as_f64) {
        f.round() as i64
    } else {
        first_token(&v)?.parse::<i64>().ok()?
    };
    u32::try_from(n).ok()
}

/// Opacity-like float options (0.0-1.0) as whole percents.
pub fn percent_option(json: &str) -> Option<u32> {
    let v: Value = serde_json::from_str(json).ok()?;
    let f = if let Some(f) = v.get("float").and_then(Value::as_f64) {
        f
    } else {
        v.get("int").and_then(Value::as_i64)? as f64
    };
    if f.is_finite() && f >= 0.0 {
        Some((f * 100.0).round() as u32)
    } else {
        None
    }
}

/// Boolean options (`int` 0 or 1).
pub fn bool_option(json: &str) -> Option<bool> {
    int_option(json).map(|n| n != 0)
}

/// String options such as `general:layout`.
pub fn str_option(json: &str) -> Option<String> {
    let v: Value = serde_json::from_str(json).ok()?;
    first_token(&v).map(str::to_owned)
}

/// Colour options. Hyprland prints colours as `AARRGGBB` hex or as an integer;
/// gradients start with their first colour.
pub fn color_option(json: &str) -> Option<Rgb> {
    let v: Value = serde_json::from_str(json).ok()?;
    if let Some(i) = v.get("int").and_then(Value::as_i64) {
        let argb = u32::try_from(i & 0xffff_ffff).ok()?;
        return Some(Rgb::new((argb >> 16) as u8, (argb >> 8) as u8, argb as u8));
    }
    let tok = first_token(&v)?.trim_start_matches("0x");
    if tok.len() == 8 && tok.is_ascii() {
        Rgb::from_hex(&tok[2..])
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn int_shapes() {
        assert_eq!(
            int_option(r#"{"option":"general:border_size","int":3,"set":true}"#),
            Some(3)
        );
        assert_eq!(
            int_option(r#"{"option":"general:gaps_in","custom":"5 5 5 5","set":true}"#),
            Some(5)
        );
        assert_eq!(int_option(r#"{"float":2.0}"#), Some(2));
        assert_eq!(int_option(r#"{"int":-1}"#), None);
        assert_eq!(int_option("not json"), None);
        assert_eq!(int_option("{}"), None);
    }

    #[test]
    fn percent_bool_and_str() {
        assert_eq!(percent_option(r#"{"float":0.9}"#), Some(90));
        assert_eq!(percent_option(r#"{"int":1}"#), Some(100));
        assert_eq!(percent_option("{}"), None);
        assert_eq!(bool_option(r#"{"int":1}"#), Some(true));
        assert_eq!(bool_option(r#"{"int":0}"#), Some(false));
        assert_eq!(str_option(r#"{"str":"master"}"#).as_deref(), Some("master"));
    }

    #[test]
    fn colour_shapes() {
        let want = Some(Rgb::new(0x33, 0xcc, 0xff));
        assert_eq!(
            color_option(r#"{"custom":"ee33ccff ee00ff99 45deg"}"#),
            want
        );
        assert_eq!(
            color_option(r#"{"int":4281584895}"#),
            Some(Rgb::new(0x33, 0xcc, 0xff))
        );
        assert_eq!(color_option("{}"), None);
    }
}
