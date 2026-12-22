//! 🔠 Converts Japanese spreadsheet halfwidth and fullwidth text.

use super::{Eval, MAX_TEXT, VALUE};

fn narrow(character: char) -> &'static [char] {
    match character {
        '\u{3001}' => &['\u{ff64}'],
        '\u{3002}' => &['\u{ff61}'],
        '\u{300c}' => &['\u{ff62}'],
        '\u{300d}' => &['\u{ff63}'],
        '\u{309b}' => &['\u{ff9e}'],
        '\u{309c}' => &['\u{ff9f}'],
        '\u{30a1}' => &['\u{ff67}'],
        '\u{30a2}' => &['\u{ff71}'],
        '\u{30a3}' => &['\u{ff68}'],
        '\u{30a4}' => &['\u{ff72}'],
        '\u{30a5}' => &['\u{ff69}'],
        '\u{30a6}' => &['\u{ff73}'],
        '\u{30a7}' => &['\u{ff6a}'],
        '\u{30a8}' => &['\u{ff74}'],
        '\u{30a9}' => &['\u{ff6b}'],
        '\u{30aa}' => &['\u{ff75}'],
        '\u{30ab}' => &['\u{ff76}'],
        '\u{30ac}' => &['\u{ff76}', '\u{ff9e}'],
        '\u{30ad}' => &['\u{ff77}'],
        '\u{30ae}' => &['\u{ff77}', '\u{ff9e}'],
        '\u{30af}' => &['\u{ff78}'],
        '\u{30b0}' => &['\u{ff78}', '\u{ff9e}'],
        '\u{30b1}' => &['\u{ff79}'],
        '\u{30b2}' => &['\u{ff79}', '\u{ff9e}'],
        '\u{30b3}' => &['\u{ff7a}'],
        '\u{30b4}' => &['\u{ff7a}', '\u{ff9e}'],
        '\u{30b5}' => &['\u{ff7b}'],
        '\u{30b6}' => &['\u{ff7b}', '\u{ff9e}'],
        '\u{30b7}' => &['\u{ff7c}'],
        '\u{30b8}' => &['\u{ff7c}', '\u{ff9e}'],
        '\u{30b9}' => &['\u{ff7d}'],
        '\u{30ba}' => &['\u{ff7d}', '\u{ff9e}'],
        '\u{30bb}' => &['\u{ff7e}'],
        '\u{30bc}' => &['\u{ff7e}', '\u{ff9e}'],
        '\u{30bd}' => &['\u{ff7f}'],
        '\u{30be}' => &['\u{ff7f}', '\u{ff9e}'],
        '\u{30bf}' => &['\u{ff80}'],
        '\u{30c0}' => &['\u{ff80}', '\u{ff9e}'],
        '\u{30c1}' => &['\u{ff81}'],
        '\u{30c2}' => &['\u{ff81}', '\u{ff9e}'],
        '\u{30c3}' => &['\u{ff6f}'],
        '\u{30c4}' => &['\u{ff82}'],
        '\u{30c5}' => &['\u{ff82}', '\u{ff9e}'],
        '\u{30c6}' => &['\u{ff83}'],
        '\u{30c7}' => &['\u{ff83}', '\u{ff9e}'],
        '\u{30c8}' => &['\u{ff84}'],
        '\u{30c9}' => &['\u{ff84}', '\u{ff9e}'],
        '\u{30ca}' => &['\u{ff85}'],
        '\u{30cb}' => &['\u{ff86}'],
        '\u{30cc}' => &['\u{ff87}'],
        '\u{30cd}' => &['\u{ff88}'],
        '\u{30ce}' => &['\u{ff89}'],
        '\u{30cf}' => &['\u{ff8a}'],
        '\u{30d0}' => &['\u{ff8a}', '\u{ff9e}'],
        '\u{30d1}' => &['\u{ff8a}', '\u{ff9f}'],
        '\u{30d2}' => &['\u{ff8b}'],
        '\u{30d3}' => &['\u{ff8b}', '\u{ff9e}'],
        '\u{30d4}' => &['\u{ff8b}', '\u{ff9f}'],
        '\u{30d5}' => &['\u{ff8c}'],
        '\u{30d6}' => &['\u{ff8c}', '\u{ff9e}'],
        '\u{30d7}' => &['\u{ff8c}', '\u{ff9f}'],
        '\u{30d8}' => &['\u{ff8d}'],
        '\u{30d9}' => &['\u{ff8d}', '\u{ff9e}'],
        '\u{30da}' => &['\u{ff8d}', '\u{ff9f}'],
        '\u{30db}' => &['\u{ff8e}'],
        '\u{30dc}' => &['\u{ff8e}', '\u{ff9e}'],
        '\u{30dd}' => &['\u{ff8e}', '\u{ff9f}'],
        '\u{30de}' => &['\u{ff8f}'],
        '\u{30df}' => &['\u{ff90}'],
        '\u{30e0}' => &['\u{ff91}'],
        '\u{30e1}' => &['\u{ff92}'],
        '\u{30e2}' => &['\u{ff93}'],
        '\u{30e3}' => &['\u{ff6c}'],
        '\u{30e4}' => &['\u{ff94}'],
        '\u{30e5}' => &['\u{ff6d}'],
        '\u{30e6}' => &['\u{ff95}'],
        '\u{30e7}' => &['\u{ff6e}'],
        '\u{30e8}' => &['\u{ff96}'],
        '\u{30e9}' => &['\u{ff97}'],
        '\u{30ea}' => &['\u{ff98}'],
        '\u{30eb}' => &['\u{ff99}'],
        '\u{30ec}' => &['\u{ff9a}'],
        '\u{30ed}' => &['\u{ff9b}'],
        '\u{30ef}' => &['\u{ff9c}'],
        '\u{30f2}' => &['\u{ff66}'],
        '\u{30f3}' => &['\u{ff9d}'],
        '\u{30f4}' => &['\u{ff73}', '\u{ff9e}'],
        '\u{30f7}' => &['\u{ff9c}', '\u{ff9e}'],
        '\u{30f8}' => &['\u{30f0}', '\u{ff9e}'],
        '\u{30f9}' => &['\u{30f1}', '\u{ff9e}'],
        '\u{30fa}' => &['\u{ff66}', '\u{ff9e}'],
        '\u{30fb}' => &['\u{ff65}'],
        '\u{30fc}' => &['\u{ff70}'],
        '\u{30fe}' => &['\u{30fd}', '\u{ff9e}'],
        _ => &[],
    }
}

fn wide(character: char) -> &'static [char] {
    match character {
        '\u{ff61}' => &['\u{3002}'],
        '\u{ff62}' => &['\u{300c}'],
        '\u{ff63}' => &['\u{300d}'],
        '\u{ff64}' => &['\u{3001}'],
        '\u{ff65}' => &['\u{30fb}'],
        '\u{ff66}' => &['\u{30f2}'],
        '\u{ff67}' => &['\u{30a1}'],
        '\u{ff68}' => &['\u{30a3}'],
        '\u{ff69}' => &['\u{30a5}'],
        '\u{ff6a}' => &['\u{30a7}'],
        '\u{ff6b}' => &['\u{30a9}'],
        '\u{ff6c}' => &['\u{30e3}'],
        '\u{ff6d}' => &['\u{30e5}'],
        '\u{ff6e}' => &['\u{30e7}'],
        '\u{ff6f}' => &['\u{30c3}'],
        '\u{ff70}' => &['\u{30fc}'],
        '\u{ff71}' => &['\u{30a2}'],
        '\u{ff72}' => &['\u{30a4}'],
        '\u{ff73}' => &['\u{30a6}'],
        '\u{ff74}' => &['\u{30a8}'],
        '\u{ff75}' => &['\u{30aa}'],
        '\u{ff76}' => &['\u{30ab}'],
        '\u{ff77}' => &['\u{30ad}'],
        '\u{ff78}' => &['\u{30af}'],
        '\u{ff79}' => &['\u{30b1}'],
        '\u{ff7a}' => &['\u{30b3}'],
        '\u{ff7b}' => &['\u{30b5}'],
        '\u{ff7c}' => &['\u{30b7}'],
        '\u{ff7d}' => &['\u{30b9}'],
        '\u{ff7e}' => &['\u{30bb}'],
        '\u{ff7f}' => &['\u{30bd}'],
        '\u{ff80}' => &['\u{30bf}'],
        '\u{ff81}' => &['\u{30c1}'],
        '\u{ff82}' => &['\u{30c4}'],
        '\u{ff83}' => &['\u{30c6}'],
        '\u{ff84}' => &['\u{30c8}'],
        '\u{ff85}' => &['\u{30ca}'],
        '\u{ff86}' => &['\u{30cb}'],
        '\u{ff87}' => &['\u{30cc}'],
        '\u{ff88}' => &['\u{30cd}'],
        '\u{ff89}' => &['\u{30ce}'],
        '\u{ff8a}' => &['\u{30cf}'],
        '\u{ff8b}' => &['\u{30d2}'],
        '\u{ff8c}' => &['\u{30d5}'],
        '\u{ff8d}' => &['\u{30d8}'],
        '\u{ff8e}' => &['\u{30db}'],
        '\u{ff8f}' => &['\u{30de}'],
        '\u{ff90}' => &['\u{30df}'],
        '\u{ff91}' => &['\u{30e0}'],
        '\u{ff92}' => &['\u{30e1}'],
        '\u{ff93}' => &['\u{30e2}'],
        '\u{ff94}' => &['\u{30e4}'],
        '\u{ff95}' => &['\u{30e6}'],
        '\u{ff96}' => &['\u{30e8}'],
        '\u{ff97}' => &['\u{30e9}'],
        '\u{ff98}' => &['\u{30ea}'],
        '\u{ff99}' => &['\u{30eb}'],
        '\u{ff9a}' => &['\u{30ec}'],
        '\u{ff9b}' => &['\u{30ed}'],
        '\u{ff9c}' => &['\u{30ef}'],
        '\u{ff9d}' => &['\u{30f3}'],
        '\u{ff9e}' => &['\u{309b}'],
        '\u{ff9f}' => &['\u{309c}'],
        _ => &[],
    }
}

fn voiced(character: char, mark: char) -> Option<char> {
    match (character, mark) {
        ('\u{30ab}', '\u{ff9e}') => Some('\u{30ac}'),
        ('\u{30ad}', '\u{ff9e}') => Some('\u{30ae}'),
        ('\u{30af}', '\u{ff9e}') => Some('\u{30b0}'),
        ('\u{30b1}', '\u{ff9e}') => Some('\u{30b2}'),
        ('\u{30b3}', '\u{ff9e}') => Some('\u{30b4}'),
        ('\u{30b5}', '\u{ff9e}') => Some('\u{30b6}'),
        ('\u{30b7}', '\u{ff9e}') => Some('\u{30b8}'),
        ('\u{30b9}', '\u{ff9e}') => Some('\u{30ba}'),
        ('\u{30bb}', '\u{ff9e}') => Some('\u{30bc}'),
        ('\u{30bd}', '\u{ff9e}') => Some('\u{30be}'),
        ('\u{30bf}', '\u{ff9e}') => Some('\u{30c0}'),
        ('\u{30c1}', '\u{ff9e}') => Some('\u{30c2}'),
        ('\u{30c4}', '\u{ff9e}') => Some('\u{30c5}'),
        ('\u{30c6}', '\u{ff9e}') => Some('\u{30c7}'),
        ('\u{30c8}', '\u{ff9e}') => Some('\u{30c9}'),
        ('\u{30cf}', '\u{ff9e}') => Some('\u{30d0}'),
        ('\u{30cf}', '\u{ff9f}') => Some('\u{30d1}'),
        ('\u{30d2}', '\u{ff9e}') => Some('\u{30d3}'),
        ('\u{30d2}', '\u{ff9f}') => Some('\u{30d4}'),
        ('\u{30d5}', '\u{ff9e}') => Some('\u{30d6}'),
        ('\u{30d5}', '\u{ff9f}') => Some('\u{30d7}'),
        ('\u{30d8}', '\u{ff9e}') => Some('\u{30d9}'),
        ('\u{30d8}', '\u{ff9f}') => Some('\u{30da}'),
        ('\u{30db}', '\u{ff9e}') => Some('\u{30dc}'),
        ('\u{30db}', '\u{ff9f}') => Some('\u{30dd}'),
        _ => None,
    }
}

/// 🔡 Converts Japanese width forms while enforcing the worksheet text limit.
pub(super) fn convert(input: &str, full: bool) -> Eval<String> {
    let mut output = String::new();
    let mut count = 0usize;
    let mut characters = input.chars().peekable();
    while let Some(character) = characters.next() {
        let mapping = if full { wide(character) } else { narrow(character) };
        let ascii = if full {
            match character { '\\' => Some('￥'), '!'..='~' => char::from_u32(character as u32 + 0xfee0), _ => None }
        } else {
            match character { '￥' => Some('\\'), '！'..='～' => char::from_u32(character as u32 - 0xfee0), _ => None }
        };
        let mut single = [character];
        if let Some(value) = ascii { single[0] = value; }
        let result = if ascii.is_some() || mapping.is_empty() { &single[..] } else { mapping };
        if full && result.len() == 1 {
            if let Some(combined) = characters.peek().and_then(|&mark| voiced(result[0], mark)) {
                characters.next();
                count += 1;
                if count > MAX_TEXT { return Err(VALUE); }
                output.push(combined);
                continue;
            }
        }
        count += result.len();
        if count > MAX_TEXT { return Err(VALUE); }
        output.extend(result);
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::convert;
    #[test]
    fn sampled_japanese_forms() {
        assert_eq!(convert("「こんにちは」・ガパヴ", false).unwrap(), "｢こんにちは｣･ｶﾞﾊﾟｳﾞ");
        assert_eq!(convert("ﾊﾟ･ｶﾞｳﾞ", true).unwrap(), "パ・ガウ゛");
        assert_eq!(convert("ABC xyz 123", true).unwrap(), "ＡＢＣ ｘｙｚ １２３");
        assert_eq!(convert("゛゜ガヷヹヺ", false).unwrap(), "ﾞﾟｶﾞﾜﾞヱﾞｦﾞ");
    }
}
