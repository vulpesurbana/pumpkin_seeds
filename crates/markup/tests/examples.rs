//! Rendert die Beispielseiten aus `examples/` und prüft das Ergebnis.
//! Neue `.txt`-Dateien in `examples/` werden automatisch mitgetestet.

use std::fs;
use std::path::PathBuf;

use pumpkin_markup::{parse, DefaultResolver, HtmlRenderer};

fn examples_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples")
}

fn render(name: &str) -> String {
    let text = fs::read_to_string(examples_dir().join(name)).expect("Beispielseite fehlt");
    HtmlRenderer::new(&DefaultResolver, "projekte:garten:kuerbis").render(&parse(&text))
}

#[test]
fn all_examples_render_safely() {
    let mut count = 0;
    for entry in fs::read_dir(examples_dir()).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "txt") {
            let html = render(path.file_name().unwrap().to_str().unwrap());
            let lower = html.to_lowercase();
            assert!(!html.is_empty(), "{path:?} ist leer");
            assert!(!lower.contains("<script"), "{path:?} enthält <script>");
            assert!(!lower.contains("href=\"javascript"), "{path:?} enthält javascript-Link");
            assert!(!lower.contains("src=\"javascript"), "{path:?} enthält javascript-Bild");
            assert!(!lower.contains("<img src=x"), "{path:?} enthält rohes <img>");
            count += 1;
        }
    }
    assert!(count >= 2, "zu wenige Beispielseiten gefunden");
}

#[test]
fn testseite_normal_part() {
    let html = render("testseite.txt");
    let expect = [
        // Überschriften
        "<h1 id=\"testseite_kürbisbeet_2027\">",
        "<h4 id=\"aufgaben\">Aufgaben</h4>",
        // Links relativ zu projekte:garten:kuerbis
        "<a href=\"/projekte/garten/start\" class=\"wikilink1\" title=\"projekte:garten:start\">Startseite</a>",
        "href=\"/projekte/schaedlinge\"",
        "<a href=\"#grenzfälle\"",
        "href=\"mailto:garten@example.org\"",
        // Tabelle: colspan, rowspan, Ausrichtung
        "<th class=\"leftalign\" colspan=\"2\">Summe</th>",
        "<td class=\"rightalign\">100 Tage</td>",
        // Listen
        "<li>Erde vorbereiten\n<ul>\n<li>Kompost einarbeiten</li>",
        "<del>Gießplan erstellen</del>",
        // Code
        "<dt>giessen.py</dt>",
        "<pre class=\"code yaml\">",
        // Medien
        "src=\"/_media/garten/kuerbis_2026.jpg\" class=\"media medialeft\"",
        "class=\"media mediacenter\" alt=\"Beetplan\"",
        "class=\"mediafile\">Aussaatkalender (PDF)</a>",
        // Zitat & Fußnote
        "<blockquote>\n<p>Tipp vom Nachbarn",
        "<div class=\"footnotes\">",
    ];
    for e in expect {
        assert!(html.contains(e), "Erwartet: {e}\n\n{html}");
    }
}

#[test]
fn testseite_edge_cases() {
    let html = render("testseite.txt");
    let expect = [
        "3 ** 4 und 10 // 2 und ein einzelnes __ Zeichen",
        "<strong>fett, <em>kursiv und <em class=\"u\">unterstrichen</em></em>, wieder fett</strong>",
        "<strong>dieser fette Text\ngeht über zwei Zeilen</strong>",
        "<em>mehr unter <a href=\"https://www.dokuwiki.org/de:wiki:syntax\"",
        "**kein fett** [[kein link]] {{kein bild.png}} und //auch nicht//",
        "**** und &#39;&#39;&#39;&#39; bleiben stehen",
        "<strong>Größe</strong>",
        "😀 → ✓ &amp; &lt; &gt; &quot; &#39;",
        "C:\\\\Windows\\\\System32",
        "title=\"projekte:garten:meine_neue_seite\"",
        "href=\"/projekte/garten/geschwister\"",
        "href=\"/projekte/eltern\"",
        "href=\"/ganz_oben\"",
        "href=\"/projekte/garten/kompost#schichten\"",
        "<a href=\"/projekte/garten/start\" class=\"wikilink1\" title=\"projekte:garten:start\"><img",
        ">https://example.org/pfad?a=1&amp;b=2</a>,",
        "(<a href=\"https://example.org/klammer\" class=\"urlextern\" rel=\"nofollow ugc\">https://example.org/klammer</a>).",
        "title=\"projekte:garten:etc:passwd\"",
        "&lt;script&gt;alert(&#39;xss&#39;)&lt;/script&gt;",
        "Text | Pipe</a></td>",
        "<td>A | B</td>",
        "<tr><th>Zeilenkopf</th><td>Wert</td></tr>",
        "<td class=\"leftalign\">links</td><td class=\"rightalign\">rechts</td><td class=\"centeralign\">mitte</td>",
        "<td>ohne Abschluss am Ende</td>",
        "  * keine Liste\n====== keine Überschrift ======\n&lt;script&gt;bleibt Text&lt;/script&gt;</pre>",
        "<pre class=\"code\">Vorformatiert mit 2 Leerzeichen.\nUnd mit Tabulator.</pre>",
        "<pre class=\"code text\">läuft bis zum Ende der Datei</pre>",
    ];
    for e in expect {
        assert!(html.contains(e), "Erwartet: {e}\n\n{html}");
    }
    assert!(!html.contains("NOTOC"));
}
