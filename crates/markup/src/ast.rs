//! Abstrakter Syntaxbaum (AST) einer Wiki-Seite.
//!
//! Der Parser erzeugt diesen Baum, die Renderer (z. B. HTML) lesen ihn.
//! So bleiben Syntax und Ausgabeformat sauber getrennt.

/// Eine komplette, geparste Seite.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Document {
    pub blocks: Vec<Block>,
}

/// Elemente auf Block-Ebene (stehen untereinander).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Block {
    /// `====== Titel ======` – Level 1 (6×`=`) bis 5 (2×`=`).
    Heading { level: u8, text: String },
    /// Normaler Absatz, aufeinanderfolgende Zeilen werden zusammengefasst.
    Paragraph(Vec<Inline>),
    /// Liste, eingerückt mit 2 Leerzeichen pro Ebene, `*` = ungeordnet, `-` = nummeriert.
    List { ordered: bool, items: Vec<ListItem> },
    /// `<code sprache>` … `</code>` oder `<file sprache name>` … `</file>`.
    Code {
        kind: CodeKind,
        lang: Option<String>,
        filename: Option<String>,
        content: String,
    },
    /// Mit 2 Leerzeichen eingerückte Zeilen (vorformatiert).
    Preformatted(String),
    /// Zitat mit `>` am Zeilenanfang, kann verschachtelt sein.
    Quote(Vec<Block>),
    /// Tabelle mit `^` (Kopfzelle) und `|` (Zelle).
    Table(Table),
    /// `----`
    HorizontalRule,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodeKind {
    Code,
    File,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListItem {
    pub content: Vec<Inline>,
    /// Verschachtelte Unterlisten.
    pub children: Vec<Block>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Table {
    pub rows: Vec<Vec<TableCell>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableCell {
    pub header: bool,
    pub align: Align,
    pub colspan: usize,
    pub rowspan: usize,
    /// `:::`-Zelle, die von einer Zelle darüber überspannt wird.
    pub hidden: bool,
    pub content: Vec<Inline>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Align {
    #[default]
    None,
    Left,
    Center,
    Right,
}

/// Elemente innerhalb einer Zeile bzw. eines Absatzes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Inline {
    Text(String),
    /// `**fett**`
    Bold(Vec<Inline>),
    /// `//kursiv//`
    Italic(Vec<Inline>),
    /// `__unterstrichen__`
    Underline(Vec<Inline>),
    /// `''monospace''`
    Monospace(Vec<Inline>),
    /// `<del>durchgestrichen</del>`
    Deleted(Vec<Inline>),
    /// `<sub>tief</sub>`
    Subscript(Vec<Inline>),
    /// `<sup>hoch</sup>`
    Superscript(Vec<Inline>),
    /// `\\` gefolgt von Leerzeichen oder Zeilenende.
    LineBreak,
    /// `%%nicht formatiert%%` oder `<nowiki>…</nowiki>`.
    Nowiki(String),
    /// `[[seite]]`, `[[ns:seite#abschnitt|Text]]`. `target` ist noch unaufgelöst.
    InternalLink {
        target: String,
        anchor: Option<String>,
        label: Option<Vec<Inline>>,
    },
    /// `[[https://…|Text]]` oder eine nackte URL im Text.
    ExternalLink {
        url: String,
        label: Option<Vec<Inline>>,
    },
    /// `<name@example.org>` oder `[[name@example.org]]`.
    EmailLink {
        address: String,
        label: Option<Vec<Inline>>,
    },
    /// `{{ns:bild.png?200|Beschriftung}}`
    Media(Media),
    /// `((Fußnote))`
    Footnote(Vec<Inline>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Media {
    pub src: String,
    pub external: bool,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub align: Align,
    pub caption: Option<String>,
    pub nolink: bool,
}
