use std::str::FromStr;

/// A color written as `#RRGGBB` in the config file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ParseRgbError;

impl FromStr for Rgb {
    type Err = ParseRgbError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let hex = s.strip_prefix('#').ok_or(ParseRgbError)?;
        // `from_str_radix` accepts a leading `+`, so check the digits first.
        if hex.len() != 6 || !hex.bytes().all(|c| c.is_ascii_hexdigit()) {
            return Err(ParseRgbError);
        }
        let channel = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).map_err(|_| ParseRgbError);
        Ok(Rgb {
            r: channel(0)?,
            g: channel(2)?,
            b: channel(4)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // #RRGGBBの文字列が、赤・緑・青の値に読み込まれる。
    #[test]
    fn parses_hex_string_into_red_green_and_blue() {
        assert_eq!(
            "#8dbcff".parse(),
            Ok(Rgb {
                r: 0x8d,
                g: 0xbc,
                b: 0xff
            })
        );
    }

    // 16進数の大文字も読み込まれる。
    #[test]
    fn parses_upper_case_hex_digits() {
        assert_eq!(
            "#FFFFFF".parse(),
            Ok(Rgb {
                r: 255,
                g: 255,
                b: 255
            })
        );
    }

    // #RRGGBBの形でない文字列は、拒否される。
    #[test]
    fn rejects_strings_not_in_hex_form() {
        for s in ["FFFFFF", "#FFF", "#FFFFFFF", "#GGGGGG", "#+FFFFF", ""] {
            assert_eq!(s.parse::<Rgb>(), Err(ParseRgbError), "{s}");
        }
    }
}
