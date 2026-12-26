//! Reading values from `hyprctl -j getoption <name>`.
//!
//! The exact JSON shape differs between option types and versions, so these
//! functions accept every shape we know of and return `None` otherwise.
//! The caller then falls back to a default.

use serde_json::Value;
use settings_core::Rgb;

/// First word of a text-shaped value: `custom`/`str` in older replies,
/// `css` (`"5 5 5 5"`) for gaps and `gradient` (`"ee33ccff 45deg"`) for colours.
fn first_token(v: &Value) -> Option<&str> {
    ["custom", "str", "css", "gradient"]
        .iter()
        .find_map(|k| v.get(*k).and_then(Value::as_str))
        .and_then(|s| s.split_whitespace().next())
}

/// Integer options (`int`) and CSS-gap options (`css`: `"5 5 5 5"`).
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

/// Hyprland reports a vector as a JSON array with exactly two coordinates.
pub fn vec2_option(json: &str) -> Option<[f32; 2]> {
    let v: Value = serde_json::from_str(json).ok()?;
    let xy: [f32; 2] = serde_json::from_value(v.get("vec2")?.clone()).ok()?;
    xy.iter().all(|v| v.is_finite()).then_some(xy)
}

/// Floating-point options (`float`, or an integer reply). Used for sensitivity
/// and scroll multipliers, which are not percentages.
pub fn float_option(json: &str) -> Option<f64> {
    let v: Value = serde_json::from_str(json).ok()?;
    let f = if let Some(f) = v.get("float").and_then(Value::as_f64) {
        f
    } else if let Some(i) = v.get("int").and_then(Value::as_i64) {
        i as f64
    } else {
        first_token(&v)?.parse::<f64>().ok()?
    };
    f.is_finite().then_some(f)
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

/// Boolean options: `bool` in Hyprland 0.57+, `int` 0 or 1 in older replies.
pub fn bool_option(json: &str) -> Option<bool> {
    let v: Value = serde_json::from_str(json).ok()?;
    if let Some(b) = v.get("bool").and_then(Value::as_bool) {
        return Some(b);
    }
    if let Some(n) = v.get("int").and_then(Value::as_i64) {
        return Some(n != 0);
    }
    first_token(&v)?.parse::<i64>().ok().map(|n| n != 0)
}

/// String options such as `general:layout` or `input:kb_options`.
/// The whole value is kept: keyboard options may contain spaces between entries.
pub fn str_option(json: &str) -> Option<String> {
    let v: Value = serde_json::from_str(json).ok()?;
    ["str", "custom"]
        .iter()
        .find_map(|k| v.get(*k).and_then(Value::as_str))
        .map(str::to_owned)
}

/// Colour options: `gradient` in Hyprland 0.57+, `custom` or an integer in
/// older replies. Gradients start with their first colour. Hyprland prints
/// `AARRGGBB` unpadded, so alpha below `0x10` (or `0x00`) shortens the token.
pub fn color_option(json: &str) -> Option<Rgb> {
    let v: Value = serde_json::from_str(json).ok()?;
    if let Some(i) = v.get("int").and_then(Value::as_i64) {
        let argb = u32::try_from(i & 0xffff_ffff).ok()?;
        return Some(Rgb::new((argb >> 16) as u8, (argb >> 8) as u8, argb as u8));
    }
    let tok = first_token(&v)?.trim_start_matches("0x");
    if tok.is_empty() || tok.len() > 8 || !tok.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let padded = format!("{tok:0>8}");
    Rgb::from_hex(&padded[2..])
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
            int_option(r#"{"option":"general:gaps_in","css":"5 5 5 5","set":true}"#),
            Some(5)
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
        assert_eq!(
            bool_option(r#"{"option":"decoration:blur:enabled","bool":true,"set":true}"#),
            Some(true)
        );
        assert_eq!(bool_option(r#"{"bool":false}"#), Some(false));
        assert_eq!(bool_option(r#"{"int":1}"#), Some(true));
        assert_eq!(bool_option(r#"{"int":0}"#), Some(false));
        assert_eq!(bool_option("{}"), None);
        assert_eq!(str_option(r#"{"str":"master"}"#).as_deref(), Some("master"));
        assert_eq!(
            str_option(r#"{"str":"ctrl:nocaps compose:ralt"}"#).as_deref(),
            Some("ctrl:nocaps compose:ralt")
        );
        assert_eq!(str_option(r#"{"str":""}"#).as_deref(), Some(""));
        assert_eq!(float_option(r#"{"float":-0.35}"#), Some(-0.35));
        assert_eq!(float_option(r#"{"int":2}"#), Some(2.0));
        assert_eq!(float_option(r#"{"float":1.0}"#), Some(1.0));
        assert_eq!(float_option("{}"), None);
        assert_eq!(float_option("not json"), None);
    }

    #[test]
    fn colour_shapes() {
        let want = Some(Rgb::new(0x33, 0xcc, 0xff));
        assert_eq!(
            color_option(
                r#"{"option":"general:col.active_border","gradient":"ee33ccff 45deg","set":true}"#
            ),
            want
        );
        assert_eq!(
            color_option(
                r#"{"option":"decoration:shadow:color","gradient":"ee1a1a1a 0deg","set":true}"#
            ),
            Some(Rgb::new(0x1a, 0x1a, 0x1a))
        );
        // Alpha below 0x10 makes Hyprland omit leading hex digits.
        assert_eq!(color_option(r#"{"gradient":"33ccff 0deg"}"#), want);
        assert_eq!(color_option(r#"{"gradient":"a33ccff 0deg"}"#), want);
        assert_eq!(
            color_option(r#"{"custom":"ee33ccff ee00ff99 45deg"}"#),
            want
        );
        assert_eq!(
            color_option(r#"{"int":4281584895}"#),
            Some(Rgb::new(0x33, 0xcc, 0xff))
        );
        assert_eq!(color_option(r#"{"gradient":"zz 0deg"}"#), None);
        assert_eq!(color_option("{}"), None);
    }
}
