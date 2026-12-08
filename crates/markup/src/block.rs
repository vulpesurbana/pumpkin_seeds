//! Block-Parser: zerlegt den Text zeilenweise in Überschriften, Absätze,
//! Listen, Tabellen, Code usw. Der Inhalt einzelner Blöcke wird anschließend
//! vom Inline-Parser verarbeitet.

use crate::ast::*;
use crate::inline::parse_inlines;

/// Parst einen kompletten Wiki-Text.
pub fn parse(input: &str) -> Document {
    let normalized = input.replace("\r\n", "\n").replace('\r', "\n");
    let lines: Vec<&str> = normalized.lines().collect();
    Document {
        blocks: parse_blocks(&lines),
    }
}

pub(crate) fn parse_blocks(lines: &[&str]) -> Vec<Block> {
    let mut blocks = Vec::new();
    let mut i = 0;

    while i < lines.len() {
        let line = lines[i];

        if line.trim().is_empty() || is_macro(line) {
            i += 1;
            continue;
        }

        if let Some((block, next)) = parse_code_block(lines, i) {
            blocks.push(block);
            i = next;
            continue;
        }

        if let Some(block) = parse_heading(line) {
            blocks.push(block);
            i += 1;
            continue;
        }

        if is_hr(line) {
            blocks.push(Block::HorizontalRule);
            i += 1;
            continue;
        }

        if is_table_line(line) {
            let start = i;
            while i < lines.len() && is_table_line(lines[i]) {
                i += 1;
            }
            blocks.push(Block::Table(parse_table(&lines[start..i])));
            continue;
        }

        if is_quote_line(line) {
            let mut inner = Vec::new();
            while i < lines.len() && is_quote_line(lines[i]) {
                inner.push(strip_quote(lines[i]));
                i += 1;
            }
            blocks.push(Block::Quote(parse_blocks(&inner)));
            continue;
        }

        if list_item(line).is_some() {
            let mut items = Vec::new();
            while i < lines.len() {
                match list_item(lines[i]) {
                    Some(item) => {
                        items.push(item);
                        i += 1;
                    }
                    None => break,
                }
            }
            let mut pos = 0;
            while pos < items.len() {
                blocks.push(build_list(&items, &mut pos));
            }
            continue;
        }

        if is_indented(line) {
            let mut text = String::new();
            while i < lines.len() && is_indented(lines[i]) && list_item(lines[i]).is_none() {
                text.push_str(strip_indent(lines[i]));
                text.push('\n');
                i += 1;
            }
            text.pop();
            blocks.push(Block::Preformatted(text));
            continue;
        }

        // Absatz: läuft bis zur Leerzeile oder bis ein anderer Block beginnt.
        let mut text = String::new();
        while i < lines.len() {
            let l = lines[i];
            if l.trim().is_empty() || (!text.is_empty() && starts_block(l)) {
                break;
            }
            if !text.is_empty() {
                text.push('\n');
            }
            text.push_str(l.trim_end());
            i += 1;
        }
        blocks.push(Block::Paragraph(parse_inlines(&text)));
    }

    blocks
}

fn starts_block(line: &str) -> bool {
    parse_heading(line).is_some()
        || is_hr(line)
        || is_table_line(line)
        || is_quote_line(line)
        || list_item(line).is_some()
        || is_indented(line)
        || is_code_start(line)
}

/// `~~NOTOC~~`, `~~NOCACHE~~` usw. werden vorerst ignoriert.
fn is_macro(line: &str) -> bool {
    let t = line.trim();
    t.len() > 4
        && t.starts_with("~~")
        && t.ends_with("~~")
        && t[2..t.len() - 2].bytes().all(|b| b.is_ascii_uppercase() || b == b'_')
}

fn parse_heading(line: &str) -> Option<Block> {
    let t = line.trim();
    let open = t.bytes().take_while(|&b| b == b'=').count();
    let close = t.bytes().rev().take_while(|&b| b == b'=').count();
    if open < 2 || close < 2 || open + close >= t.len() {
        return None;
    }
    let text = t[open..t.len() - close].trim();
    if text.is_empty() {
        return None;
    }
    // 6× '=' → Level 1, 2× '=' → Level 5
    let level = (7 - open.min(6)).clamp(1, 5) as u8;
    Some(Block::Heading {
        level,
        text: text.to_string(),
    })
}

fn is_hr(line: &str) -> bool {
    let t = line.trim();
    t.len() >= 4 && t.bytes().all(|b| b == b'-')
}

fn is_table_line(line: &str) -> bool {
    line.starts_with('^') || line.starts_with('|')
}

fn is_quote_line(line: &str) -> bool {
    line.starts_with('>')
}

fn strip_quote(line: &str) -> &str {
    let s = &line[1..];
    if s.starts_with('>') {
        s
    } else {
        s.trim_start()
    }
}

fn is_indented(line: &str) -> bool {
    line.starts_with("  ") || line.starts_with('\t')
}

fn strip_indent(line: &str) -> &str {
    if let Some(rest) = line.strip_prefix('\t') {
        rest
    } else {
        &line[2..]
    }
}

/// Listenpunkt: mindestens 2 Leerzeichen (oder ein Tab) Einzug, dann `*` oder `-`.
/// Liefert (Ebene, nummeriert?, Inhalt).
fn list_item(line: &str) -> Option<(usize, bool, &str)> {
    let mut width = 0;
    let mut start = None;
    for (k, c) in line.char_indices() {
        match c {
            ' ' => width += 1,
            '\t' => width += 2,
            _ => {
                start = Some(k);
                break;
            }
        }
    }
    let start = start?;
    if width < 2 {
        return None;
    }
    let rest = &line[start..];
    let ordered = match rest.as_bytes()[0] {
        b'*' => false,
        b'-' => true,
        _ => return None,
    };
    Some((width / 2, ordered, rest[1..].trim()))
}

fn build_list(items: &[(usize, bool, &str)], pos: &mut usize) -> Block {
    let (depth, ordered, _) = items[*pos];
    let mut out: Vec<ListItem> = Vec::new();

    while *pos < items.len() {
        let (d, o, text) = items[*pos];
        if d < depth {
            break;
        }
        if d == depth {
            if o != ordered && !out.is_empty() {
                break; // Listentyp wechselt → neue Liste
            }
            out.push(ListItem {
                content: parse_inlines(text),
                children: Vec::new(),
            });
            *pos += 1;
        } else {
            let child = build_list(items, pos);
            match out.last_mut() {
                Some(last) => last.children.push(child),
                None => out.push(ListItem {
                    content: Vec::new(),
                    children: vec![child],
                }),
            }
        }
    }

    Block::List { ordered, items: out }
}

fn code_tag(line: &str) -> Option<(CodeKind, &'static str, &str)> {
    let t = line.trim_start();
    let (kind, tag) = if t.starts_with("<code") {
        (CodeKind::Code, "code")
    } else if t.starts_with("<file") {
        (CodeKind::File, "file")
    } else {
        return None;
    };
    let after = &t[1 + tag.len()..];
    if after.starts_with('>') || after.starts_with(' ') {
        Some((kind, tag, after))
    } else {
        None
    }
}

fn is_code_start(line: &str) -> bool {
    code_tag(line).is_some_and(|(_, _, after)| after.contains('>'))
}

fn parse_code_block(lines: &[&str], i: usize) -> Option<(Block, usize)> {
    let (kind, tag, after) = code_tag(lines[i])?;
    let gt = after.find('>')?;
    let mut attrs = after[..gt].split_whitespace();
    let lang = attrs.next().filter(|s| *s != "-").map(str::to_string);
    let filename = attrs.next().map(str::to_string);
    let close = format!("</{tag}>");

    let mut content = String::new();
    let mut current: &str = &after[gt + 1..];
    let mut j = i;
    loop {
        if let Some(p) = current.find(&close) {
            content.push_str(&current[..p]);
            break;
        }
        content.push_str(current);
        j += 1;
        if j >= lines.len() {
            break; // nicht geschlossen: bis zum Ende als Code werten
        }
        content.push('\n');
        current = lines[j];
    }

    let content = content.strip_prefix('\n').unwrap_or(&content);
    let content = content.strip_suffix('\n').unwrap_or(content).to_string();
    Some((
        Block::Code {
            kind,
            lang,
            filename,
            content,
        },
        j + 1,
    ))
}

fn parse_table(lines: &[&str]) -> Table {
    let mut rows: Vec<Vec<TableCell>> = lines.iter().map(|l| parse_row(l.trim_end())).collect();
    resolve_rowspans(&mut rows);
    Table { rows }
}

/// Sucht `pat` ab `from`; liefert die Position direkt dahinter.
fn skip_past(s: &str, from: usize, pat: &str) -> Option<usize> {
    s[from..].find(pat).map(|p| from + p + pat.len())
}

fn parse_row(line: &str) -> Vec<TableCell> {
    let b = line.as_bytes();
    let mut delims: Vec<(usize, u8)> = Vec::new();
    let mut k = 0;
    while k < b.len() {
        // Trennzeichen in Links, Medien und %%…%% ignorieren
        let skip = if b[k..].starts_with(b"[[") {
            skip_past(line, k + 2, "]]")
        } else if b[k..].starts_with(b"{{") {
            skip_past(line, k + 2, "}}")
        } else if b[k..].starts_with(b"%%") {
            skip_past(line, k + 2, "%%")
        } else {
            None
        };
        if let Some(next) = skip {
            k = next;
            continue;
        }
        if b[k] == b'^' || b[k] == b'|' {
            delims.push((k, b[k]));
        }
        k += 1;
    }
    // Fehlendes Trennzeichen am Zeilenende tolerieren
    if let Some(&(last, _)) = delims.last() {
        if !line[last + 1..].trim().is_empty() {
            delims.push((line.len(), b'|'));
        }
    }

    let mut cells: Vec<TableCell> = Vec::new();
    for w in delims.windows(2) {
        let (start, d) = w[0];
        let end = w[1].0;
        let raw = &line[start + 1..end];

        // `||` direkt hintereinander → vorherige Zelle über mehrere Spalten
        if raw.is_empty() {
            if let Some(last) = cells.last_mut() {
                last.colspan += 1;
                continue;
            }
        }

        let left = raw.len() - raw.trim_start_matches(' ').len();
        let right = raw.len() - raw.trim_end_matches(' ').len();
        let text = raw.trim();
        let align = if text.is_empty() {
            Align::None
        } else if left >= 2 && right >= 2 {
            Align::Center
        } else if left >= 2 {
            Align::Right
        } else if right >= 2 {
            Align::Left
        } else {
            Align::None
        };
        let hidden = text == ":::";
        cells.push(TableCell {
            header: d == b'^',
            align,
            colspan: 1,
            rowspan: 1,
            hidden,
            content: if hidden { Vec::new() } else { parse_inlines(text) },
        });
    }
    cells
}

/// `:::`-Zellen der Zelle darüber zuschlagen (rowspan).
fn resolve_rowspans(rows: &mut [Vec<TableCell>]) {
    let col_starts: Vec<Vec<usize>> = rows
        .iter()
        .map(|row| {
            let mut c = 0;
            row.iter()
                .map(|cell| {
                    let s = c;
                    c += cell.colspan;
                    s
                })
                .collect()
        })
        .collect();
    let mut origins: Vec<Vec<Option<(usize, usize)>>> =
        rows.iter().map(|r| vec![None; r.len()]).collect();

    for r in 0..rows.len() {
        for ci in 0..rows[r].len() {
            if !rows[r][ci].hidden {
                continue;
            }
            let above = if r == 0 {
                None
            } else {
                let col = col_starts[r][ci];
                col_starts[r - 1].iter().position(|&s| s == col)
            };
            match above {
                Some(ai) => {
                    let origin = origins[r - 1][ai].unwrap_or((r - 1, ai));
                    rows[origin.0][origin.1].rowspan += 1;
                    origins[r][ci] = Some(origin);
                }
                None => rows[r][ci].hidden = false,
            }
        }
    }
}
