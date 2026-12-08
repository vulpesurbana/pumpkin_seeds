//! Inline-Parser: Formatierungen, Links, Medien und Fußnoten innerhalb
//! eines Absatzes, einer Listenzeile oder Tabellenzelle.

use crate::ast::{Align, Inline, Media};

type Ctor = fn(Vec<Inline>) -> Inline;

/// Paarweise Formatierungen: (öffnen, schließen, Knoten).
const PAIRS: &[(&str, &str, Ctor)] = &[
    ("**", "**", Inline::Bold),
    ("__", "__", Inline::Underline),
    ("''", "''", Inline::Monospace),
    ("<del>", "</del>", Inline::Deleted),
    ("<sub>", "</sub>", Inline::Subscript),
    ("<sup>", "</sup>", Inline::Superscript),
    ("((", "))", Inline::Footnote),
];

pub fn parse_inlines(s: &str) -> Vec<Inline> {
    let mut out = Vec::new();
    let mut text = String::new();
    let mut i = 0;

    while i < s.len() {
        if let Some((node, next)) = try_construct(s, i) {
            if !text.is_empty() {
                out.push(Inline::Text(std::mem::take(&mut text)));
            }
            out.push(node);
            i = next;
            continue;
        }
        let ch = s[i..].chars().next().expect("i liegt auf einer Zeichengrenze");
        text.push(ch);
        i += ch.len_utf8();
    }
    if !text.is_empty() {
        out.push(Inline::Text(text));
    }
    out
}

/// Versucht, an Position `i` ein Inline-Element zu erkennen.
/// Liefert den Knoten und die Position direkt dahinter.
fn try_construct(s: &str, i: usize) -> Option<(Inline, usize)> {
    let rest = &s[i..];

    // Unformatierter Text hat Vorrang vor allem anderen
    if let Some(inner) = rest.strip_prefix("%%") {
        if let Some(end) = inner.find("%%") {
            return Some((Inline::Nowiki(inner[..end].to_string()), i + 2 + end + 2));
        }
    }
    if let Some(inner) = rest.strip_prefix("<nowiki>") {
        if let Some(end) = inner.find("</nowiki>") {
            return Some((Inline::Nowiki(inner[..end].to_string()), i + 8 + end + 9));
        }
    }

    // Links und Medien
    if let Some(inner) = rest.strip_prefix("[[") {
        if let Some(end) = inner.find("]]") {
            return Some((parse_link(&inner[..end]), i + 2 + end + 2));
        }
    }
    if let Some(inner) = rest.strip_prefix("{{") {
        if let Some(end) = inner.find("}}") {
            if !inner[..end].trim().is_empty() {
                return Some((parse_media(&inner[..end]), i + 2 + end + 2));
            }
        }
    }

    // Nackte URLs automatisch verlinken
    if let Some(found) = autolink(s, i) {
        return Some(found);
    }

    // E-Mail in spitzen Klammern
    if rest.starts_with('<') {
        if let Some(end) = rest.find('>') {
            let inner = &rest[1..end];
            if is_email(inner) {
                return Some((
                    Inline::EmailLink {
                        address: inner.to_string(),
                        label: None,
                    },
                    i + end + 1,
                ));
            }
        }
    }

    // Kursiv: `//`, aber nicht als Teil von `http://`
    if rest.starts_with("//") && !s[..i].ends_with(':') {
        if let Some(end) = find_close(rest, 2, "//") {
            if end > 2 {
                return Some((Inline::Italic(parse_inlines(&rest[2..end])), i + end + 2));
            }
        }
    }

    for (open, close, ctor) in PAIRS {
        if rest.starts_with(open) {
            if let Some(end) = find_close(rest, open.len(), close) {
                if end > open.len() {
                    let inner = parse_inlines(&rest[open.len()..end]);
                    return Some((ctor(inner), i + end + close.len()));
                }
            }
        }
    }

    // Zeilenumbruch: `\\` gefolgt von Leerraum oder Ende
    if let Some(after) = rest.strip_prefix("\\\\") {
        match after.chars().next() {
            None => return Some((Inline::LineBreak, i + 2)),
            Some(c) if c.is_whitespace() => return Some((Inline::LineBreak, i + 2 + c.len_utf8())),
            _ => {}
        }
    }

    None
}

/// Sucht das schließende Trennzeichen und überspringt dabei Links, Medien
/// und `%%…%%`, damit z. B. `**[[a|b**c]]**` nicht falsch geschlossen wird.
fn find_close(rest: &str, from: usize, close: &str) -> Option<usize> {
    let b = rest.as_bytes();
    let c = close.as_bytes();
    let mut k = from;
    while k < b.len() {
        if b[k..].starts_with(c) {
            let part_of_url = close == "//" && k > 0 && b[k - 1] == b':';
            if !part_of_url {
                return Some(k);
            }
        }
        let skip = [("[[", "]]"), ("{{", "}}"), ("%%", "%%")]
            .iter()
            .find(|(o, _)| b[k..].starts_with(o.as_bytes()))
            .and_then(|(_, cl)| rest[k + 2..].find(cl).map(|p| k + 2 + p + cl.len()));
        k = skip.unwrap_or(k + 1);
    }
    None
}

fn autolink(s: &str, i: usize) -> Option<(Inline, usize)> {
    let rest = &s[i..];
    let is_www = rest.starts_with("www.");
    if !(rest.starts_with("http://") || rest.starts_with("https://") || rest.starts_with("ftp://") || is_www) {
        return None;
    }
    // Nur am Wortanfang
    if let Some(prev) = s[..i].chars().next_back() {
        if prev.is_alphanumeric() || prev == '/' || prev == '.' {
            return None;
        }
    }
    let len = rest
        .find(|c: char| c.is_whitespace() || "<>\"[]{}|".contains(c))
        .unwrap_or(rest.len());
    let url = rest[..len].trim_end_matches(['.', ',', ';', ':', '!', '?', ')', '\'']);
    let min_len = if is_www { 5 } else { rest.find("://").unwrap() + 4 };
    if url.len() < min_len {
        return None;
    }
    let node = if is_www {
        Inline::ExternalLink {
            url: format!("http://{url}"),
            label: Some(vec![Inline::Text(url.to_string())]),
        }
    } else {
        Inline::ExternalLink {
            url: url.to_string(),
            label: None,
        }
    };
    Some((node, i + url.len()))
}

pub(crate) fn is_external_url(target: &str) -> bool {
    match target.split_once("://") {
        Some((scheme, rest)) => {
            !scheme.is_empty()
                && !rest.is_empty()
                && scheme.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
        }
        None => false,
    }
}

fn is_email(s: &str) -> bool {
    let Some((user, domain)) = s.split_once('@') else {
        return false;
    };
    !user.is_empty()
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !domain.contains('@')
        && !s.chars().any(|c| c.is_whitespace() || "<>\"'()[]".contains(c))
}

fn parse_link(inner: &str) -> Inline {
    let (target, label) = match inner.split_once('|') {
        Some((t, l)) => (t.trim(), Some(l.trim())),
        None => (inner.trim(), None),
    };
    let label = label.filter(|l| !l.is_empty()).map(parse_inlines);

    if is_external_url(target) {
        return Inline::ExternalLink {
            url: target.to_string(),
            label,
        };
    }
    if target.starts_with("www.") {
        return Inline::ExternalLink {
            url: format!("http://{target}"),
            label: label.or_else(|| Some(vec![Inline::Text(target.to_string())])),
        };
    }
    let mail = target.strip_prefix("mailto:").unwrap_or(target);
    if is_email(mail) {
        return Inline::EmailLink {
            address: mail.to_string(),
            label,
        };
    }

    let (page, anchor) = match target.split_once('#') {
        Some((p, a)) => (p.trim(), Some(a.trim().to_string()).filter(|a| !a.is_empty())),
        None => (target, None),
    };
    Inline::InternalLink {
        target: page.to_string(),
        anchor,
        label,
    }
}

fn parse_media(inner: &str) -> Inline {
    let (src_part, caption) = match inner.split_once('|') {
        Some((s, c)) => (s, Some(c.trim().to_string()).filter(|c| !c.is_empty())),
        None => (inner, None),
    };
    // Leerzeichen links/rechts bestimmen die Ausrichtung
    let align = match (src_part.starts_with(' '), src_part.ends_with(' ')) {
        (true, true) => Align::Center,
        (true, false) => Align::Right,
        (false, true) => Align::Left,
        (false, false) => Align::None,
    };
    let src_part = src_part.trim();
    let (src, params) = src_part.split_once('?').unwrap_or((src_part, ""));

    let mut width = None;
    let mut height = None;
    let mut nolink = false;
    for p in params.split('&').map(str::trim) {
        if p == "nolink" {
            nolink = true;
        } else if let Some((w, h)) = p.split_once('x') {
            if let (Ok(w), Ok(h)) = (w.parse(), h.parse()) {
                width = Some(w);
                height = Some(h);
            }
        } else if let Ok(w) = p.parse() {
            width = Some(w);
        }
    }

    Inline::Media(Media {
        src: src.to_string(),
        external: is_external_url(src),
        width,
        height,
        align,
        caption,
        nolink,
    })
}
