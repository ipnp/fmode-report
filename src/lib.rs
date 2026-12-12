use std::error::Error;
use std::fmt;

pub const PERM_MASK: u32 = 0o7777;
pub const MAX_ST_MODE: u32 = 0o177777;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mode {
    bits: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParsedMode {
    raw: u32,
    mode: Mode,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModeError {
    Empty,
    NonOctal(char),
    TooManyDigits,
    OutOfRange,
}

impl fmt::Display for ModeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ModeError::Empty => write!(f, "mode is empty"),
            ModeError::NonOctal(ch) => write!(f, "non-octal digit: {ch}"),
            ModeError::TooManyDigits => write!(f, "mode has more than 6 octal digits"),
            ModeError::OutOfRange => write!(f, "mode exceeds 0o177777"),
        }
    }
}

impl Error for ModeError {}

fn push_quoted(out: &mut String, value: &str) {
    out.push('"');
    out.push_str(value);
    out.push('"');
}

impl Mode {
    pub fn from_bits(bits: u32) -> Self {
        Mode { bits: bits & PERM_MASK }
    }

    pub fn bits(self) -> u32 {
        self.bits
    }

    pub fn octal(self) -> String {
        format!("{:04o}", self.bits)
    }

    pub fn symbolic(self) -> String {
        let masks = [
            0o400, 0o200, 0o100,
            0o040, 0o020, 0o010,
            0o004, 0o002, 0o001,
        ];
        let letters = ['r', 'w', 'x', 'r', 'w', 'x', 'r', 'w', 'x'];
        let mut chars = ['-'; 9];
        for (idx, (mask, letter)) in masks.iter().zip(letters.iter()).enumerate() {
            if self.bits & *mask != 0 {
                chars[idx] = *letter;
            }
        }
        if self.bits & 0o4000 != 0 {
            chars[2] = if chars[2] == 'x' { 's' } else { 'S' };
        }
        if self.bits & 0o2000 != 0 {
            chars[5] = if chars[5] == 'x' { 's' } else { 'S' };
        }
        if self.bits & 0o1000 != 0 {
            chars[8] = if chars[8] == 'x' { 't' } else { 'T' };
        }
        chars.iter().collect()
    }

    pub fn special_labels(self) -> Vec<&'static str> {
        let mut labels = Vec::new();
        if self.bits & 0o4000 != 0 { labels.push("setuid"); }
        if self.bits & 0o2000 != 0 { labels.push("setgid"); }
        if self.bits & 0o1000 != 0 { labels.push("sticky"); }
        labels
    }
}

impl ParsedMode {
    pub fn raw(self) -> u32 {
        self.raw
    }

    pub fn mode(self) -> Mode {
        self.mode
    }

    pub fn is_normalized(self) -> bool {
        self.raw == self.mode.bits()
    }

    pub fn report_json(self, input: &str) -> String {
        let mut out = String::new();
        out.push('{');
        push_quoted(&mut out, "input");
        out.push(':');
        push_quoted(&mut out, input);
        out.push(',');
        push_quoted(&mut out, "octal");
        out.push(':');
        push_quoted(&mut out, &self.mode.octal());
        out.push(',');
        push_quoted(&mut out, "symbolic");
        out.push(':');
        push_quoted(&mut out, &self.mode.symbolic());
        out.push(',');
        push_quoted(&mut out, "normalized");
        out.push(':');
        out.push_str(if self.is_normalized() { "true" } else { "false" });
        out.push(',');
        push_quoted(&mut out, "special");
        out.push(':');
        out.push('[');
        for (idx, label) in self.mode.special_labels().iter().enumerate() {
            if idx > 0 { out.push(','); }
            push_quoted(&mut out, label);
        }
        out.push(']');
        out.push('}');
        out
    }
}

pub fn parse_mode(input: &str) -> Result<ParsedMode, ModeError> {
    if input.is_empty() {
        return Err(ModeError::Empty);
    }
    let digits = input.strip_prefix("0o").unwrap_or(input);
    if digits.is_empty() {
        return Err(ModeError::Empty);
    }
    if digits.len() > 6 {
        return Err(ModeError::TooManyDigits);
    }
    let mut raw = 0u32;
    for ch in digits.chars() {
        let digit = ch.to_digit(8).ok_or(ModeError::NonOctal(ch))?;
        raw = raw * 8 + digit;
    }
    if raw > MAX_ST_MODE {
        return Err(ModeError::OutOfRange);
    }
    Ok(ParsedMode { raw, mode: Mode::from_bits(raw) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_plain_and_prefixed_modes() {
        assert_eq!(parse_mode("755").unwrap().mode().octal(), "0755");
        assert_eq!(parse_mode("0o755").unwrap().mode().octal(), "0755");
    }

    #[test]
    fn normalizes_file_type_bits() {
        let parsed = parse_mode("100755").unwrap();
        assert!(!parsed.is_normalized());
        assert_eq!(parsed.mode().octal(), "0755");
    }

    #[test]
    fn keeps_special_bits() {
        let mode = parse_mode("4755").unwrap().mode();
        assert_eq!(mode.symbolic(), "rwsr-xr-x");
        assert_eq!(mode.special_labels(), vec!["setuid"]);
    }

    #[test]
    fn reports_json_shape() {
        let report = parse_mode("100644").unwrap().report_json("100644");
        assert!(report.contains("normalized"));
        assert!(report.contains("false"));
        assert!(report.contains("0644"));
        assert!(report.contains("special"));
    }

    #[test]
    fn rejects_bad_input() {
        assert_eq!(parse_mode(""), Err(ModeError::Empty));
        assert_eq!(parse_mode("0o"), Err(ModeError::Empty));
        assert_eq!(parse_mode("888"), Err(ModeError::NonOctal('8')));
        assert_eq!(parse_mode("1234567"), Err(ModeError::TooManyDigits));
        assert_eq!(parse_mode("777777"), Err(ModeError::OutOfRange));
    }
}
