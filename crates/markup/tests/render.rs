use pumpkin_markup::ast::{Block, Inline};
use pumpkin_markup::id::{clean_id, resolve_id};
use pumpkin_markup::{parse, to_html, DefaultResolver, HtmlRenderer, Resolver};

fn html_on(page: &str, input: &str) -> String {
    HtmlRenderer::new(&DefaultResolver, page).render(&parse(input))
}

// ---------- Überschriften & Absätze ----------

#[test]
fn heading_levels() {
    let html = to_html("====== Eins ======\n===== Zwei =====\n== Fünf ==");
    assert!(html.contains("<h1 id=\"eins\">Eins</h1>"));
    assert!(html.contains("<h2 id=\"zwei\">Zwei</h2>"));
    assert!(html.contains("<h5 id=\"fünf\">Fünf</h5>"));
}

#[test]
fn duplicate_heading_ids_are_unique() {
    let html = to_html("==== Test ====\n==== Test ====");
    assert!(html.contains("id=\"test\""));
    assert!(html.contains("id=\"test1\""));
}

#[test]
fn paragraphs_merge_lines_and_split_on_blank() {
    let doc = parse("Zeile eins\nZeile zwei\n\nNeuer Absatz");
    assert_eq!(doc.blocks.len(), 2);
    assert_eq!(
        to_html("a\nb\n\nc"),
        "<p>a\nb</p>\n<p>c</p>\n"
    );
}

#[test]
fn heading_ends_paragraph() {
    let doc = parse("Text\n==== Titel ====\nmehr");
    assert_eq!(doc.blocks.len(), 3);
}

// ---------- Inline-Formatierung ----------

#[test]
fn basic_formatting() {
    let html = to_html("**f** //k// __u__ ''m'' <del>d</del> <sub>2</sub> <sup>3</sup>");
    assert!(html.contains("<strong>f</strong>"));
    assert!(html.contains("<em>k</em>"));
    assert!(html.contains("<em class=\"u\">u</em>"));
    assert!(html.contains("<code>m</code>"));
    assert!(html.contains("<del>d</del>"));
    assert!(html.contains("<sub>2</sub>"));
    assert!(html.contains("<sup>3</sup>"));
}

#[test]
fn nested_formatting() {
    assert_eq!(
        to_html("**fett //und kursiv//**"),
        "<p><strong>fett <em>und kursiv</em></strong></p>\n"
    );
}

#[test]
fn unclosed_markers_stay_literal() {
    assert_eq!(to_html("a ** b"), "<p>a ** b</p>\n");
    assert_eq!(to_html("2 // 3"), "<p>2 // 3</p>\n");
}

#[test]
fn italic_is_not_confused_by_urls() {
    let html = to_html("//siehe https://example.org//");
    assert!(html.starts_with("<p><em>siehe <a href=\"https://example.org\""), "{html}");
    assert!(html.contains("</a></em>"));
}

#[test]
fn formatting_spans_lines() {
    assert!(to_html("**fett\nüber zwei**").contains("<strong>fett\nüber zwei</strong>"));
}

#[test]
fn nowiki_and_percent() {
    assert_eq!(to_html("%%**nicht fett**%%"), "<p>**nicht fett**</p>\n");
    assert_eq!(to_html("<nowiki>//roh//</nowiki>"), "<p>//roh//</p>\n");
}

#[test]
fn line_break() {
    assert_eq!(to_html("a\\\\ b"), "<p>a<br />\nb</p>\n");
    // ohne folgendes Leerzeichen kein Umbruch
    assert_eq!(to_html("C:\\\\x"), "<p>C:\\\\x</p>\n");
}

#[test]
fn footnotes() {
    let html = to_html("Text((Mehr dazu)) weiter");
    assert!(html.contains("<sup><a href=\"#fn__1\" id=\"fnt__1\" class=\"fn_top\">1)</a></sup>"));
    assert!(html.contains("<div class=\"footnotes\">"));
    assert!(html.contains("Mehr dazu</div>"));
}

// ---------- Links ----------

#[test]
fn internal_links_resolve_namespaces() {
    let page = "projekte:blender:start";
    assert!(html_on(page, "[[modelle]]").contains("href=\"/projekte/blender/modelle\""));
    assert!(html_on(page, "[[:start]]").contains("href=\"/start\""));
    assert!(html_on(page, "[[wiki:syntax]]").contains("href=\"/wiki/syntax\""));
    assert!(html_on(page, "[[..:ideen]]").contains("href=\"/projekte/ideen\""));
    assert!(html_on(page, "[[.:unter:seite]]").contains("href=\"/projekte/blender/unter/seite\""));
}

#[test]
fn internal_link_with_label_and_anchor() {
    let html = to_html("[[Meine Seite#Erste Schritte|Ein **schöner** Link]]");
    assert!(html.contains("href=\"/meine_seite#erste_schritte\""), "{html}");
    assert!(html.contains("Ein <strong>schöner</strong> Link</a>"));
}

#[test]
fn same_page_anchor() {
    let html = to_html("[[#oben]]");
    assert!(html.contains("<a href=\"#oben\""), "{html}");
}

#[test]
fn missing_pages_are_red() {
    struct OnlyStart;
    impl Resolver for OnlyStart {
        fn page_exists(&self, id: &str) -> bool {
            id == "start"
        }
    }
    let html = HtmlRenderer::new(&OnlyStart, "").render(&parse("[[start]] [[fehlt]]"));
    assert!(html.contains("class=\"wikilink1\" title=\"start\""));
    assert!(html.contains("class=\"wikilink2\" title=\"fehlt\""));
}

#[test]
fn external_links() {
    let html = to_html("[[https://dokuwiki.org|DokuWiki]] und https://rust-lang.org.");
    assert!(html.contains("<a href=\"https://dokuwiki.org\" class=\"urlextern\" rel=\"nofollow ugc\">DokuWiki</a>"));
    // Satzzeichen am Ende gehört nicht zur URL
    assert!(html.contains(">https://rust-lang.org</a>."));
    assert!(to_html("www.example.org").contains("href=\"http://www.example.org\""));
}

#[test]
fn email_links() {
    assert!(to_html("<info@example.org>").contains("href=\"mailto:info@example.org\""));
    assert!(to_html("[[info@example.org|Mail]]").contains(">Mail</a>"));
}

// ---------- Sicherheit ----------

#[test]
fn html_is_escaped() {
    let html = to_html("<script>alert('x')</script> & \"zitat\"");
    assert!(!html.contains("<script>"));
    assert!(html.contains("&lt;script&gt;alert(&#39;x&#39;)&lt;/script&gt; &amp; &quot;zitat&quot;"));
}

#[test]
fn javascript_urls_are_never_links() {
    for input in [
        "[[javascript:alert(1)|klick]]",
        "[[javascript://%0aalert(1)|klick]]",
        "{{javascript://x.png}}",
        "[[data://text/html,<b>x</b>|x]]",
    ] {
        let html = to_html(input);
        assert!(!html.to_lowercase().contains("href=\"javascript"), "{input} → {html}");
        assert!(!html.to_lowercase().contains("src=\"javascript"), "{input} → {html}");
        assert!(!html.contains("href=\"data:"), "{input} → {html}");
    }
}

#[test]
fn ids_cannot_escape_data_dir() {
    assert_eq!(clean_id("../../etc/passwd"), "etc:passwd");
    assert_eq!(clean_id("..:..:geheim"), "geheim");
    assert_eq!(resolve_id("a:b", "..:..:..:x"), "x");
    assert_eq!(clean_id("  Mein Projekt : Seite Eins "), "mein_projekt:seite_eins");
    assert_eq!(clean_id("Grüße/Übersicht"), "grüße:übersicht");
}

// ---------- Listen ----------

#[test]
fn nested_lists() {
    let doc = parse("  * eins\n    * eins.a\n  * zwei\n  - nummeriert");
    assert_eq!(doc.blocks.len(), 2, "{doc:#?}");
    match &doc.blocks[0] {
        Block::List { ordered, items } => {
            assert!(!ordered);
            assert_eq!(items.len(), 2);
            assert_eq!(items[0].children.len(), 1);
        }
        other => panic!("Liste erwartet, war {other:?}"),
    }
    let html = to_html("  * a\n    * b\n  * c");
    assert_eq!(html, "<ul>\n<li>a\n<ul>\n<li>b</li>\n</ul>\n</li>\n<li>c</li>\n</ul>\n");
}

#[test]
fn ordered_list_and_inline_in_items() {
    let html = to_html("  - **erstens**\n  - [[zweitens]]");
    assert!(html.starts_with("<ol>\n<li><strong>erstens</strong></li>"));
    assert!(html.contains("href=\"/zweitens\""));
}

// ---------- Code, Vorformatiert, Zitat, Linie ----------

#[test]
fn code_block() {
    let html = to_html("<code rust>\nfn main() { println!(\"<hi>\"); }\n</code>");
    assert_eq!(
        html,
        "<pre class=\"code rust\">fn main() { println!(&quot;&lt;hi&gt;&quot;); }</pre>\n"
    );
}

#[test]
fn code_block_keeps_wiki_syntax_raw() {
    let html = to_html("<code>\n**kein fett**\n\n  * keine Liste\n</code>");
    assert!(html.contains("**kein fett**\n\n  * keine Liste"));
}

#[test]
fn file_block() {
    let html = to_html("<file toml Cargo.toml>\n[package]\n</file>");
    assert!(html.contains("<dt>Cargo.toml</dt>"));
    assert!(html.contains("<pre class=\"file toml\">[package]</pre>"));
}

#[test]
fn preformatted() {
    assert_eq!(to_html("  eingerückt\n  //roh//"), "<pre class=\"code\">eingerückt\n//roh//</pre>\n");
    // Wie in DokuWiki: eingerücktes `*` ist immer ein Listenpunkt
    assert!(to_html("  **x**").starts_with("<ul>"));
}

#[test]
fn quotes() {
    let html = to_html("> Zitat\n> weiter\n>> verschachtelt");
    assert!(html.starts_with("<blockquote>\n<p>Zitat\nweiter</p>\n<blockquote>"), "{html}");
}

#[test]
fn horizontal_rule() {
    assert_eq!(to_html("----"), "<hr />\n");
}

#[test]
fn macros_are_ignored() {
    assert_eq!(to_html("~~NOTOC~~\nText"), "<p>Text</p>\n");
}

// ---------- Tabellen ----------

#[test]
fn table_basic() {
    let html = to_html("^ Name ^ Wert ^\n| a | [[x|Link mit | Pipe]] |");
    assert!(html.contains("<tr><th>Name</th><th>Wert</th></tr>"), "{html}");
    assert!(html.contains("Link mit | Pipe</a></td>"), "{html}");
}

#[test]
fn table_colspan_and_alignment() {
    let html = to_html("^ Kopf über zwei ||\n|  rechts|links  |\n|  mitte  | x |");
    assert!(html.contains("<th colspan=\"2\">Kopf über zwei</th>"), "{html}");
    assert!(html.contains("<td class=\"rightalign\">rechts</td><td class=\"leftalign\">links</td>"), "{html}");
    assert!(html.contains("<td class=\"centeralign\">mitte</td>"), "{html}");
}

#[test]
fn table_rowspan() {
    let html = to_html("| a | b |\n| ::: | c |\n| ::: | d |");
    assert!(html.contains("<td rowspan=\"3\">a</td>"), "{html}");
    assert!(html.contains("<tr><td>c</td></tr>"), "{html}");
}

#[test]
fn row_header_cells() {
    let html = to_html("^ Zeile | Wert |");
    assert!(html.contains("<tr><th>Zeile</th><td>Wert</td></tr>"), "{html}");
}

// ---------- Medien ----------

#[test]
fn media_image() {
    let html = html_on("projekte:start", "{{ bild.png?200 |Ein Bild}}");
    assert!(html.contains("src=\"/_media/projekte/bild.png\""), "{html}");
    assert!(html.contains("class=\"media mediacenter\""));
    assert!(html.contains("alt=\"Ein Bild\""));
    assert!(html.contains("width=\"200\""));
}

#[test]
fn media_size_and_nolink() {
    let html = to_html("{{:logo.png?64x32&nolink}}");
    assert!(html.contains("width=\"64\" height=\"32\""));
    assert!(!html.contains("<a "));
}

#[test]
fn media_non_image_is_download_link() {
    let html = to_html("{{doku:anleitung.pdf}}");
    assert!(html.contains("<a href=\"/_media/doku/anleitung.pdf\" class=\"mediafile\">anleitung.pdf</a>"), "{html}");
}

#[test]
fn image_inside_link() {
    let doc = parse("[[start|{{logo.png}}]]");
    let Block::Paragraph(inl) = &doc.blocks[0] else { panic!() };
    let Inline::InternalLink { label: Some(label), .. } = &inl[0] else { panic!("{inl:?}") };
    assert!(matches!(label[0], Inline::Media(_)));
}

// ---------- Robustheit ----------

#[test]
fn never_panics_on_odd_input() {
    for input in [
        "", "\n\n", "[[", "]]", "{{", "**", "//", "((", "<code", "<code>", "^", "|", "||||",
        "| ::: |", "====", "  *", "  -", ">", "\\\\", "ä**ö**ü", "[[ä|ö", "| [[a|b",
        "%%", "%%ä", "<file - >x", "www.", "https://", "<@>", "\r\n\r\n**x**\r\n",
    ] {
        let _ = to_html(input);
    }
}
