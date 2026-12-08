//! Seiten-IDs bereinigen und auflösen.
//!
//! Eine Seiten-ID wie `projekte:blender:start` entspricht später der Datei
//! `data/pages/projekte/blender/start.txt`. Deshalb muss jede ID so bereinigt
//! werden, dass sie niemals aus dem Datenordner herausführen kann (`..`).

/// Bereinigt eine Seiten- oder Medien-ID nach DokuWiki-Art:
/// Kleinbuchstaben, Leerzeichen → `_`, `/` und `;` → `:`, leere und
/// reine Punkt-Segmente (`..`) werden entfernt.
pub fn clean_id(raw: &str) -> String {
    let mut s = String::with_capacity(raw.len());
    for c in raw.trim().chars() {
        for lc in c.to_lowercase() {
            let mapped = match lc {
                '/' | ';' => ':',
                c if c.is_alphanumeric() || matches!(c, '_' | '-' | '.' | ':') => c,
                _ => '_',
            };
            s.push(mapped);
        }
    }
    s.split(':')
        .map(clean_segment)
        .filter(|seg| !seg.is_empty())
        .collect::<Vec<_>>()
        .join(":")
}

fn clean_segment(seg: &str) -> String {
    let mut out = String::with_capacity(seg.len());
    let mut last_underscore = false;
    for c in seg.chars() {
        if c == '_' {
            if !last_underscore {
                out.push(c);
            }
            last_underscore = true;
        } else {
            out.push(c);
            last_underscore = false;
        }
    }
    out.trim_matches(|c| matches!(c, '_' | '.' | '-')).to_string()
}

/// Namespace einer Seite: `projekte:blender:start` → `projekte:blender`.
pub fn namespace_of(page_id: &str) -> &str {
    page_id.rsplit_once(':').map(|(ns, _)| ns).unwrap_or("")
}

/// Löst einen Link relativ zur aktuellen Seite auf (DokuWiki-Regeln):
///
/// * `seite` → im selben Namespace wie die aktuelle Seite
/// * `ns:seite` → absolut
/// * `:seite` → absolut ab Wurzel
/// * `.:seite` / `..:seite` → relativ (aktueller / übergeordneter Namespace)
pub fn resolve_id(current_page: &str, raw: &str) -> String {
    let raw = raw.trim();
    if raw.is_empty() {
        return clean_id(current_page);
    }
    let ns = namespace_of(current_page);

    let full = if let Some(abs) = raw.strip_prefix(':') {
        abs.to_string()
    } else if raw.starts_with('.') {
        let mut parts: Vec<&str> = if ns.is_empty() { Vec::new() } else { ns.split(':').collect() };
        let mut rest = raw;
        loop {
            if let Some(r) = rest.strip_prefix("..:") {
                parts.pop();
                rest = r;
            } else if let Some(r) = rest.strip_prefix(".:") {
                rest = r;
            } else {
                break;
            }
        }
        parts.push(rest.trim_start_matches('.'));
        parts.join(":")
    } else if raw.contains(':') || ns.is_empty() {
        raw.to_string()
    } else {
        format!("{ns}:{raw}")
    };
    clean_id(&full)
}

/// ID für eine Überschrift (Sprungziel), z. B. `Erste Schritte` → `erste_schritte`.
pub fn section_id(title: &str) -> String {
    let mut out = String::new();
    let mut last_sep = false;
    for c in title.chars().flat_map(char::to_lowercase) {
        if c.is_alphanumeric() {
            out.push(c);
            last_sep = false;
        } else if !last_sep {
            out.push('_');
            last_sep = true;
        }
    }
    let trimmed = out.trim_matches('_');
    if trimmed.is_empty() {
        "section".to_string()
    } else {
        trimmed.to_string()
    }
}
