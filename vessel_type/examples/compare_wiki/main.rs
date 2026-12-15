//! Compare a saved MediaWiki parse response with the reviewed catalog.
//! This tool never modifies the source tree or downloads data.

mod normalize;

use normalize::normalize_unique;
use serde_json::Value;
use strum::IntoEnumIterator;
use vessel_type::VesselType;

/// 目标表格的表头签名（清洗 wikitext 格式后逐字比较）。
const TARGET_HEADER: [&str; 3] = ["全称", "二字简称", "字母缩写"];
/// 行数健全性下限，防止页面结构变化解析出残表仍继续生成。
const MIN_ROWS: [usize; 2] = [20, 3];

fn main() -> Result<(), String> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or("请提供 MediaWiki parse JSON 文件路径")?;
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let (player, enemy) = parse_tables(&extract_wikitext(&text)?)?;
    let rows = assemble(player, enemy)?;
    let mut differences = 0;
    for row in &rows {
        match VesselType::from_chinese(&row.chinese) {
            Some(kind) if kind.as_full_name() == row.full && kind.wiki_code() == row.english => {
                continue;
            }
            Some(kind) => println!(
                "变化 {}: {} / {} → {} / {}",
                row.chinese,
                kind.as_full_name(),
                kind.wiki_code(),
                row.full,
                row.english
            ),
            None => println!("新增 {}: {} / {}", row.chinese, row.full, row.english),
        }
        differences += 1;
    }
    for kind in VesselType::iter() {
        if kind != VesselType::无 && !rows.iter().any(|row| row.chinese == kind.as_chinese()) {
            println!("缺失 {}", kind.as_chinese());
            differences += 1;
        }
    }
    println!("比较 {} 个条目，有 {differences} 处差异。", rows.len());
    Ok(())
}

fn extract_wikitext(body: &str) -> Result<String, String> {
    let value: Value = serde_json::from_str(body).map_err(|e| format!("JSON 解析: {e}"))?;
    value["parse"]["wikitext"]
        .as_str()
        .map(str::to_string)
        .ok_or_else(|| "API 响应缺少 parse.wikitext 字段".to_string())
}

// ---------------------------------------------------------------------------
// 解析（从 wikitext 表格到数据行）
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
struct Row {
    full: String,
    chinese: String,
    english: String,
}

type Tables = (Vec<Row>, Vec<Row>);

fn parse_tables(wikitext: &str) -> Result<Tables, String> {
    let mut hits: Vec<Vec<Row>> = Vec::new();
    for lines in split_tables(wikitext) {
        let parsed: Vec<Option<Vec<String>>> = lines.iter().map(|l| parse_row(l)).collect();
        let cells: Vec<Vec<String>> = parsed.into_iter().flatten().collect();
        if cells.is_empty() || cells[0] != TARGET_HEADER {
            continue;
        }
        if cells[1..].iter().any(|row| row.len() != 3) {
            return Err("目标表格列数异常，预期每行 3 列".into());
        }
        let rows = cells[1..]
            .iter()
            .filter(|c| c.iter().any(|s| !s.is_empty()))
            .map(|c| Row {
                full: c[0].clone(),
                chinese: c[1].clone(),
                english: c[2].clone(),
            })
            .collect();
        hits.push(rows);
    }
    if hits.len() != 2 {
        return Err(format!(
            "目标表格命中 {} 张（预期 2 张），页面结构可能已变化",
            hits.len()
        ));
    }
    let [player, enemy] = hits.try_into().unwrap();
    if player.len() < MIN_ROWS[0] {
        return Err(format!(
            "玩家表行数异常：{} < {}",
            player.len(),
            MIN_ROWS[0]
        ));
    }
    if enemy.len() < MIN_ROWS[1] {
        return Err(format!("敌方表行数异常：{} < {}", enemy.len(), MIN_ROWS[1]));
    }
    Ok((player, enemy))
}

fn split_tables(wikitext: &str) -> Vec<Vec<&str>> {
    let mut tables = Vec::new();
    let mut depth = 0usize;
    let mut current: Vec<&str> = Vec::new();
    for raw in wikitext.lines() {
        let line = raw.trim();
        if line.starts_with("{|") {
            depth += 1;
            if depth == 1 {
                current = Vec::new();
            }
        } else if line.starts_with("|}") {
            if depth == 1 {
                tables.push(current.clone());
            }
            depth = depth.saturating_sub(1);
        } else if depth >= 1 {
            current.push(line);
        }
    }
    tables
}

fn parse_row(line: &str) -> Option<Vec<String>> {
    if line.starts_with("|-") {
        return None;
    }
    let (body, sep) = match line.strip_prefix('!') {
        Some(rest) => (rest, "!!"),
        None => (line.strip_prefix('|')?, "||"),
    };
    Some(body.split(sep).map(clean_cell).collect())
}

fn clean_cell(cell: &str) -> String {
    let mut s = remove_html_tags(&cell.replace("&nbsp;", " "));
    s = remove_wiki_templates(&s);
    s = resolve_wiki_links(&s);
    s.replace("''", "").trim().to_string()
}

fn remove_html_tags(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut depth: u32 = 0;
    for c in s.chars() {
        match c {
            '<' => depth += 1,
            '>' => depth = depth.saturating_sub(1),
            _ if depth == 0 => out.push(c),
            _ => {}
        }
    }
    out
}

/// 不支持嵌套（舰种表未用到）。
fn remove_wiki_templates(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '{' && chars.peek() == Some(&'{') {
            chars.next();
            let mut depth = 1;
            for c2 in chars.by_ref() {
                match c2 {
                    '{' => depth += 1,
                    '}' => {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    _ => {}
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn resolve_wiki_links(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '[' && chars.peek() == Some(&'[') {
            chars.next();
            let mut inner = String::new();
            let mut closed = false;
            while let Some(c2) = chars.next() {
                if c2 == ']' && chars.peek() == Some(&']') {
                    chars.next();
                    closed = true;
                    break;
                }
                inner.push(c2);
            }
            if closed {
                out.push_str(
                    inner
                        .rsplit_once('|')
                        .map_or(inner.as_str(), |(_, label)| label),
                );
            } else {
                out.push('[');
                out.push_str(&inner);
            }
        } else {
            out.push(c);
        }
    }
    out
}

// ---------------------------------------------------------------------------
// 校验与组装
// ---------------------------------------------------------------------------

/// 检查两张表之间的名称和缩写冲突。
fn assemble(mut player: Vec<Row>, enemy: Vec<Row>) -> Result<Vec<Row>, String> {
    player.extend(enemy);
    let normalized = normalize_unique(player.iter().map(|row| row.english.as_str()))?;
    for (row, english) in player.iter_mut().zip(normalized) {
        row.english = english;
    }
    for row in &player {
        if row.full.is_empty() || row.chinese.is_empty() || row.english.is_empty() {
            return Err(format!("存在空单元格：{}/{}", row.full, row.chinese));
        }
    }
    let check_unique = |name: &str, values: Vec<&str>| -> Result<(), String> {
        if values
            .iter()
            .collect::<std::collections::HashSet<_>>()
            .len()
            != values.len()
        {
            return Err(format!("{name}域存在重复"));
        }
        Ok(())
    };
    check_unique("简称", player.iter().map(|r| r.chinese.as_str()).collect())?;
    check_unique("全称", player.iter().map(|r| r.full.as_str()).collect())?;

    Ok(player)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reject_incomplete_table_rows() {
        let result = parse_tables("{|\n! 全称 !! 二字简称 !! 字母缩写\n| 补给舰 || 补给\n|}");
        assert!(result.unwrap_err().contains("列数"));
    }

    #[test]
    fn resolve_wiki_markup_and_keep_reference_codes() {
        let cells = parse_row("| [[导弹大型巡洋舰]] || 大巡 || ＣＢＧ").unwrap();
        assert_eq!(cells, ["导弹大型巡洋舰", "大巡", "ＣＢＧ"]);
        assert_eq!(normalize_unique([cells[2].as_str()]).unwrap(), ["CBG"]);
    }
}
