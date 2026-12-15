use std::collections::HashMap;

/// Normalize explicitly supported Latin lookalikes, without transliterating words.
///
/// ASCII spelling and case remain unchanged. This is a deliberately bounded
/// character map, not a Unicode confusable skeleton: a skeleton may lowercase
/// uppercase I or merge digits and letters, which would change existing codes.
pub fn normalize_abbreviation(input: &str) -> Result<String, String> {
    let mut output = String::with_capacity(input.len());
    for original in input.chars() {
        let ch = match original {
            '\u{ff01}'..='\u{ff5e}' => char::from_u32(original as u32 - 0xfee0).unwrap(),
            // Cyrillic and Greek capitals with an ASCII Latin counterpart.
            'А' | 'Α' => 'A',
            'В' | 'Β' => 'B',
            'С' | 'Ϲ' => 'C',
            'Е' | 'Ε' => 'E',
            'Н' | 'Η' => 'H',
            'І' | 'Ι' => 'I',
            'Ј' => 'J',
            'К' | 'Κ' => 'K',
            'М' | 'Μ' => 'M',
            'Ν' => 'N',
            'О' | 'Ο' => 'O',
            'Р' | 'Ρ' => 'P',
            'Ѕ' => 'S',
            'Т' | 'Τ' => 'T',
            'Х' | 'Χ' => 'X',
            'У' | 'Υ' => 'Y',
            'Ζ' => 'Z',
            // Lowercase lookalikes remain lowercase.
            'а' => 'a',
            'с' | 'ϲ' => 'c',
            'е' => 'e',
            'һ' => 'h',
            'і' => 'i',
            'ј' | 'ϳ' => 'j',
            'о' | 'ο' => 'o',
            'р' | 'ρ' => 'p',
            'ѕ' => 's',
            'х' => 'x',
            'у' => 'y',
            ch if ch.is_ascii() => ch,
            _ => {
                return Err(format!(
                    "缩写 {input:?} 包含未支持字符 {original:?} (U+{:04X})",
                    original as u32
                ));
            }
        };
        output.push(ch);
    }
    if output.is_empty()
        || (output != "?"
            && !output
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || ch == '_'))
    {
        return Err(format!("缩写 {input:?} 归一化后不是合法 ASCII 代号"));
    }
    Ok(output)
}

/// Check collisions after normalization, before any generated file is replaced.
pub fn normalize_unique<'a>(
    inputs: impl IntoIterator<Item = &'a str>,
) -> Result<Vec<String>, String> {
    let mut seen = HashMap::new();
    let mut output = Vec::new();
    for raw in inputs {
        let normalized = normalize_abbreviation(raw)?;
        if let Some(previous) = seen.insert(normalized.clone(), raw) {
            return Err(format!(
                "缩写归一化重名：{previous:?} 与 {raw:?} 都映射为 {normalized:?}"
            ));
        }
        output.push(normalized);
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_characters_across_scripts_and_widths() {
        assert_eq!(normalize_abbreviation("КР").unwrap(), "KP");
        assert_eq!(
            normalize_abbreviation("АВCΕНІЈΚΜΝОΡЅТΧΥΖ").unwrap(),
            "ABCEHIJKMNOPSTXYZ"
        );
        assert_eq!(
            normalize_abbreviation("асеһіјоρѕху").unwrap(),
            "acehijopsxy"
        );
        assert_eq!(normalize_abbreviation("ＢＢＧ_２").unwrap(), "BBG_2");
        assert!(normalize_abbreviation("ＣVЛ").is_err());
        assert_eq!(normalize_abbreviation("Еlitе").unwrap(), "Elite");
    }

    #[test]
    fn preserves_ascii_case_and_the_question_mark_sentinel() {
        for text in ["KP", "CVL", "Elite", "Airfield", "NO", "?"] {
            assert_eq!(normalize_abbreviation(text).unwrap(), text);
        }
        assert_eq!(normalize_abbreviation("？").unwrap(), "?");
    }

    #[test]
    fn rejects_unknown_unicode_and_invalid_codes() {
        for text in ["", "Ж", "λ", "é", "航母", "A B", "B/G", "BB?"] {
            assert!(normalize_abbreviation(text).is_err(), "accepted {text:?}");
        }
    }

    #[test]
    fn rejects_collisions_created_by_normalization() {
        assert!(normalize_unique(["KP", "КР"]).is_err());
        assert!(normalize_unique(["BB", "ＢＢ"]).is_err());
        assert!(normalize_unique(["CV", "CV"]).is_err());
        assert_eq!(
            normalize_unique(["Еlitе", "ΚΡ", "?"]).unwrap(),
            ["Elite", "KP", "?"]
        );
    }
}
