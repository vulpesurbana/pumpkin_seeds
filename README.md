# 🎃 Pumpkin Seeds

Ein Wiki im Stil von [DokuWiki](https://www.dokuwiki.org), geschrieben in Rust.
Seiten werden als einfache Textdateien in **DokuWiki-Syntax** gespeichert, ganz ohne Datenbank.

> Status: **Phase 1** – Der Markup-Parser und das Kommandozeilen-Tool funktionieren, der Webserver folgt.

## Aufbau

```
pumpkin_seeds/
├── crates/
│   ├── markup/        # Parser: Wiki-Text → AST → HTML (keine Abhängigkeiten)
│   │   ├── src/ast.rs      Syntaxbaum
│   │   ├── src/block.rs    Block-Parser (Überschriften, Listen, Tabellen, Code …)
│   │   ├── src/inline.rs   Inline-Parser (fett, kursiv, Links, Medien …)
│   │   ├── src/id.rs       Seiten-IDs bereinigen und auflösen
│   │   ├── src/html.rs     HTML-Renderer
│   │   └── tests/          Tests
│   └── cli/           # Kommandozeilen-Tool `pumpkin`
│       └── src/page.rs     Seitenvorlage mit Hell/Dunkel-Umschalter
└── examples/
    ├── syntax.txt       # Übersicht aller Syntaxelemente
    ├── testseite.txt    # realistische Seite + Grenzfälle (wird bei `cargo test` geprüft)
    └── ryouko-installation.txt  # technische Doku: Installation des fiktiven „Ryouko OS“
```

Jede `.txt`-Datei in `examples/` wird bei `cargo test` automatisch gerendert und auf
unsichere Ausgabe geprüft (`crates/markup/tests/examples.rs`). Für `testseite.txt` gibt es
zusätzlich konkrete Erwartungen. Neue Grenzfälle trägt man am besten dort ein.

Ablauf: **Text → Block-Parser → Inline-Parser → AST → HTML-Renderer**.
Weil der AST ein eigener Zwischenschritt ist, kommen später weitere Ausgaben dazu,
ohne den Parser anzufassen, z. B. ein Inhaltsverzeichnis, Klartext für die Suche oder Markdown-Export.

## Ausprobieren

```bash
cargo test                                        # alle Tests
cargo run -p pumpkin-cli -- examples/syntax.txt   # HTML ausgeben
cargo run -p pumpkin-cli -- examples/syntax.txt --standalone > syntax.html   # fertige Seite
cargo run -p pumpkin-cli -- examples/syntax.txt --ast                        # Syntaxbaum ansehen
cargo run -p pumpkin-cli -- examples/testseite.txt --page projekte:garten:kuerbis -s > testseite.html
cargo run -p pumpkin-cli -- examples/ryouko-installation.txt --page doku:ryouko:installation -s > ryouko.html
echo "**Hallo** [[welt]]" | cargo run -p pumpkin-cli -- --page projekte:start
```

Mit `--standalone` entsteht eine fertige HTML-Seite mit **Hell/Dunkel-Umschalter** oben rechts.
Ohne eigene Wahl folgt sie der Systemeinstellung; die Wahl wird im Browser gespeichert.

Als Bibliothek:

```rust
let html = pumpkin_markup::to_html("====== Hallo ======\nDas ist **fett**.");
```

## Unterstützte Syntax

| Element | Syntax |
|---|---|
| Überschriften | `====== H1 ======` bis `== H5 ==` |
| Formatierung | `**fett**` `//kursiv//` `__unterstrichen__` `''mono''` `<del>` `<sub>` `<sup>` |
| Zeilenumbruch | `\\` + Leerzeichen |
| Roh-Text | `%%…%%`, `<nowiki>…</nowiki>` |
| Interne Links | `[[seite]]`, `[[ns:seite#abschnitt\|Text]]`, `[[:absolut]]`, `[[..:relativ]]` |
| Externe Links | `[[https://…\|Text]]`, nackte URLs, `www.…`, `<mail@…>` |
| Medien | `{{bild.png?200\|Titel}}`, `{{ zentriert.png }}`, `?64x32`, `&nolink` |
| Listen | `  *` ungeordnet, `  -` nummeriert, 2 Leerzeichen pro Ebene |
| Tabellen | `^` Kopf, `\|` Zelle, `\|\|` colspan, `:::` rowspan, Ausrichtung über Leerzeichen |
| Code | `<code sprache>…</code>`, `<file sprache name>…</file>`, 2 Leerzeichen eingerückt |
| Zitate | `>` und `>>` |
| Fußnoten | `((Text))` |
| Linie | `----` |

**Sicherheit:** Aller Text wird HTML-escaped. Links und Bilder akzeptieren nur `http`, `https`, `ftp` und `mailto`.
Seiten-IDs werden so bereinigt, dass `..` niemals aus dem Datenordner herausführt.

## Fahrplan

- [x] **Phase 1 – Markup:** Parser, AST, HTML-Renderer, CLI, Tests
- [ ] **Phase 2 – Speicher (`crates/store`):** Seiten unter `data/pages/ns/seite.txt`, Revisionen in `data/attic/`, Changelog
- [ ] **Phase 3 – Webserver (`crates/server`, axum):** Anzeigen, Bearbeiten, Vorschau, Seitenindex, rote Links für fehlende Seiten
- [ ] **Phase 4 – Extras:** Diff zwischen Revisionen, Volltextsuche, Medien-Upload, Login & ACL, Inhaltsverzeichnis
- [ ] **Markup-Ausbau:** Interwiki-Links (`[[wp>Rust]]`), Syntax-Highlighting, Plugin-Schnittstelle für eigene Syntax
