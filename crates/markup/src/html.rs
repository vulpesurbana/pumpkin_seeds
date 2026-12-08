//! HTML-Renderer für den AST.
//!
//! Aller Text wird HTML-escaped, Links werden nur mit sicheren Schemata
//! (http, https, ftp, mailto) ausgegeben – so ist kein Skript-Code über
//! Wiki-Text einschleusbar.

use std::collections::HashMap;

use crate::ast::*;
use crate::id::{resolve_id, section_id};

/// Verbindung zur Außenwelt: Wie sehen URLs aus, und existiert eine Seite?
/// Der spätere Webserver implementiert das mit Zugriff auf den Seitenspeicher.
pub trait Resolver {
    fn page_url(&self, id: &str) -> String {
        format!("/{}", id.replace(':', "/"))
    }
    /// Nicht existierende Seiten werden als rote Links (`wikilink2`) dargestellt.
    fn page_exists(&self, _id: &str) -> bool {
        true
    }
    fn media_url(&self, id: &str) -> String {
        format!("/_media/{}", id.replace(':', "/"))
    }
}

/// Standard-URLs, alle Seiten gelten als vorhanden.
pub struct DefaultResolver;
impl Resolver for DefaultResolver {}

pub struct HtmlRenderer<'a> {
    resolver: &'a dyn Resolver,
    current_page: String,
    footnotes: Vec<String>,
    section_ids: HashMap<String, usize>,
}

impl<'a> HtmlRenderer<'a> {
    /// `current_page` ist die ID der gerenderten Seite, z. B. `projekte:start`;
    /// relative Links werden von dort aus aufgelöst.
    pub fn new(resolver: &'a dyn Resolver, current_page: &str) -> Self {
        Self {
            resolver,
            current_page: current_page.to_string(),
            footnotes: Vec::new(),
            section_ids: HashMap::new(),
        }
    }

    pub fn render(mut self, doc: &Document) -> String {
        let mut out = String::new();
        for b in &doc.blocks {
            self.block(b, &mut out);
        }
        if !self.footnotes.is_empty() {
            out.push_str("<div class=\"footnotes\">\n");
            for (n, f) in self.footnotes.iter().enumerate() {
                let n = n + 1;
                out.push_str(&format!(
                    "<div class=\"fn\"><sup><a href=\"#fnt__{n}\" id=\"fn__{n}\" class=\"fn_bot\">{n})</a></sup> {f}</div>\n"
                ));
            }
            out.push_str("</div>\n");
        }
        out
    }

    fn unique_section_id(&mut self, title: &str) -> String {
        let base = section_id(title);
        let count = self.section_ids.entry(base.clone()).or_insert(0);
        let id = if *count == 0 { base } else { format!("{base}{count}") };
        *count += 1;
        id
    }

    fn block(&mut self, block: &Block, out: &mut String) {
        match block {
            Block::Heading { level, text } => {
                let id = self.unique_section_id(text);
                out.push_str(&format!(
                    "<h{level} id=\"{}\">{}</h{level}>\n",
                    escape(&id),
                    escape(text)
                ));
            }
            Block::Paragraph(inlines) => {
                out.push_str("<p>");
                self.inlines(inlines, out);
                out.push_str("</p>\n");
            }
            Block::List { ordered, items } => {
                let tag = if *ordered { "ol" } else { "ul" };
                out.push_str(&format!("<{tag}>\n"));
                for item in items {
                    out.push_str("<li>");
                    self.inlines(&item.content, out);
                    if !item.children.is_empty() {
                        out.push('\n');
                        for child in &item.children {
                            self.block(child, out);
                        }
                    }
                    out.push_str("</li>\n");
                }
                out.push_str(&format!("</{tag}>\n"));
            }
            Block::Code {
                kind,
                lang,
                filename,
                content,
            } => {
                let class = lang
                    .as_deref()
                    .map(|l| format!(" {}", css_class(l)))
                    .unwrap_or_default();
                match kind {
                    CodeKind::Code => {
                        out.push_str(&format!("<pre class=\"code{class}\">{}</pre>\n", escape(content)))
                    }
                    CodeKind::File => {
                        let name = filename.as_deref().unwrap_or("Datei");
                        out.push_str(&format!(
                            "<dl class=\"file\">\n<dt>{}</dt>\n<dd><pre class=\"file{class}\">{}</pre></dd>\n</dl>\n",
                            escape(name),
                            escape(content)
                        ));
                    }
                }
            }
            Block::Preformatted(text) => {
                out.push_str(&format!("<pre class=\"code\">{}</pre>\n", escape(text)));
            }
            Block::Quote(blocks) => {
                out.push_str("<blockquote>\n");
                for b in blocks {
                    self.block(b, out);
                }
                out.push_str("</blockquote>\n");
            }
            Block::Table(table) => self.table(table, out),
            Block::HorizontalRule => out.push_str("<hr />\n"),
        }
    }

    fn table(&mut self, table: &Table, out: &mut String) {
        out.push_str("<div class=\"table\"><table class=\"inline\">\n");
        for row in &table.rows {
            out.push_str("<tr>");
            for cell in row.iter().filter(|c| !c.hidden) {
                let tag = if cell.header { "th" } else { "td" };
                out.push('<');
                out.push_str(tag);
                match cell.align {
                    Align::Left => out.push_str(" class=\"leftalign\""),
                    Align::Center => out.push_str(" class=\"centeralign\""),
                    Align::Right => out.push_str(" class=\"rightalign\""),
                    Align::None => {}
                }
                if cell.colspan > 1 {
                    out.push_str(&format!(" colspan=\"{}\"", cell.colspan));
                }
                if cell.rowspan > 1 {
                    out.push_str(&format!(" rowspan=\"{}\"", cell.rowspan));
                }
                out.push('>');
                self.inlines(&cell.content, out);
                out.push_str(&format!("</{tag}>"));
            }
            out.push_str("</tr>\n");
        }
        out.push_str("</table></div>\n");
    }

    fn inlines(&mut self, items: &[Inline], out: &mut String) {
        for item in items {
            self.inline(item, out);
        }
    }

    fn wrap(&mut self, open: &str, close: &str, inner: &[Inline], out: &mut String) {
        out.push_str(open);
        self.inlines(inner, out);
        out.push_str(close);
    }

    fn inline(&mut self, node: &Inline, out: &mut String) {
        match node {
            Inline::Text(t) => out.push_str(&escape(t)),
            Inline::Bold(c) => self.wrap("<strong>", "</strong>", c, out),
            Inline::Italic(c) => self.wrap("<em>", "</em>", c, out),
            Inline::Underline(c) => self.wrap("<em class=\"u\">", "</em>", c, out),
            Inline::Monospace(c) => self.wrap("<code>", "</code>", c, out),
            Inline::Deleted(c) => self.wrap("<del>", "</del>", c, out),
            Inline::Subscript(c) => self.wrap("<sub>", "</sub>", c, out),
            Inline::Superscript(c) => self.wrap("<sup>", "</sup>", c, out),
            Inline::LineBreak => out.push_str("<br />\n"),
            Inline::Nowiki(t) => out.push_str(&escape(t)),
            Inline::InternalLink { target, anchor, label } => {
                let id = resolve_id(&self.current_page, target);
                let same_page = target.trim().is_empty();
                let mut href = if same_page { String::new() } else { self.resolver.page_url(&id) };
                if let Some(a) = anchor {
                    href.push('#');
                    href.push_str(&section_id(a));
                }
                let class = if same_page || self.resolver.page_exists(&id) {
                    "wikilink1"
                } else {
                    "wikilink2"
                };
                out.push_str(&format!(
                    "<a href=\"{}\" class=\"{class}\" title=\"{}\">",
                    escape(&href),
                    escape(&id)
                ));
                match label {
                    Some(l) => self.inlines(l, out),
                    None if same_page => out.push_str(&escape(anchor.as_deref().unwrap_or(""))),
                    // Wie DokuWiki: ohne Linktext nur den Seitennamen ohne Namespace zeigen
                    None => out.push_str(&escape(id.rsplit(':').next().unwrap_or(&id))),
                }
                out.push_str("</a>");
            }
            Inline::ExternalLink { url, label } => {
                if !is_safe_url(url) {
                    match label {
                        Some(l) => self.inlines(l, out),
                        None => out.push_str(&escape(url)),
                    }
                    return;
                }
                out.push_str(&format!(
                    "<a href=\"{}\" class=\"urlextern\" rel=\"nofollow ugc\">",
                    escape(url)
                ));
                match label {
                    Some(l) => self.inlines(l, out),
                    None => out.push_str(&escape(url)),
                }
                out.push_str("</a>");
            }
            Inline::EmailLink { address, label } => {
                out.push_str(&format!("<a href=\"mailto:{}\" class=\"mail\">", escape(address)));
                match label {
                    Some(l) => self.inlines(l, out),
                    None => out.push_str(&escape(address)),
                }
                out.push_str("</a>");
            }
            Inline::Media(m) => self.media(m, out),
            Inline::Footnote(content) => {
                let mut inner = String::new();
                self.inlines(content, &mut inner);
                self.footnotes.push(inner);
                let n = self.footnotes.len();
                out.push_str(&format!(
                    "<sup><a href=\"#fn__{n}\" id=\"fnt__{n}\" class=\"fn_top\">{n})</a></sup>"
                ));
            }
        }
    }

    fn media(&mut self, m: &Media, out: &mut String) {
        let url = if m.external {
            if !is_safe_url(&m.src) {
                out.push_str(&escape(&m.src));
                return;
            }
            m.src.clone()
        } else {
            self.resolver.media_url(&resolve_id(&self.current_page, &m.src))
        };
        let align = match m.align {
            Align::Left => " medialeft",
            Align::Right => " mediaright",
            Align::Center => " mediacenter",
            Align::None => "",
        };

        if is_image(&m.src) {
            let alt = m.caption.as_deref().unwrap_or("");
            let mut img = format!(
                "<img src=\"{}\" class=\"media{align}\" alt=\"{}\"",
                escape(&url),
                escape(alt)
            );
            if !alt.is_empty() {
                img.push_str(&format!(" title=\"{}\"", escape(alt)));
            }
            if let Some(w) = m.width {
                img.push_str(&format!(" width=\"{w}\""));
            }
            if let Some(h) = m.height {
                img.push_str(&format!(" height=\"{h}\""));
            }
            img.push_str(" loading=\"lazy\" />");
            if m.nolink {
                out.push_str(&img);
            } else {
                out.push_str(&format!("<a href=\"{}\" class=\"media\">{img}</a>", escape(&url)));
            }
        } else {
            let name = m.caption.clone().unwrap_or_else(|| {
                m.src.rsplit([':', '/']).next().unwrap_or(&m.src).to_string()
            });
            out.push_str(&format!(
                "<a href=\"{}\" class=\"mediafile{align}\">{}</a>",
                escape(&url),
                escape(&name)
            ));
        }
    }
}

/// Text für HTML maskieren.
pub fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

fn css_class(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
        .collect()
}

fn is_safe_url(url: &str) -> bool {
    let lower = url.trim_start().to_ascii_lowercase();
    ["http://", "https://", "ftp://", "mailto:"]
        .iter()
        .any(|p| lower.starts_with(p))
}

fn is_image(src: &str) -> bool {
    let path = src.split(['?', '#']).next().unwrap_or(src);
    let ext = path.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    matches!(
        ext.as_str(),
        "png" | "jpg" | "jpeg" | "gif" | "svg" | "webp" | "bmp" | "avif"
    )
}
