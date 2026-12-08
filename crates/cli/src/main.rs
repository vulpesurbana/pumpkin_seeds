//! `pumpkin` – rendert DokuWiki-Text als HTML.
//!
//! Beispiele:
//!   pumpkin examples/syntax.txt
//!   pumpkin examples/syntax.txt --standalone > seite.html
//!   cat seite.txt | pumpkin --page projekte:start
//!   pumpkin examples/syntax.txt --ast

use std::io::Read;
use std::process::exit;

use pumpkin_markup::ast::Block;
use pumpkin_markup::html::escape;
use pumpkin_markup::{parse, DefaultResolver, HtmlRenderer};

const HELP: &str = "pumpkin – DokuWiki-Text nach HTML

Aufruf: pumpkin [DATEI] [OPTIONEN]
Ohne DATEI wird von der Standardeingabe gelesen.

Optionen:
  -p, --page ID      Seiten-ID für relative Links (z. B. projekte:start)
  -s, --standalone   Komplette HTML-Seite mit einfachem Stylesheet ausgeben
      --ast          Syntaxbaum statt HTML ausgeben (zum Debuggen)
  -h, --help         Diese Hilfe
";

const CSS: &str = "body{font-family:system-ui,sans-serif;max-width:52rem;margin:2rem auto;padding:0 1rem;line-height:1.55;color:#222}
h1,h2,h3,h4,h5{color:#7a3e00}pre{background:#f6f3ee;border:1px solid #e2d9cc;padding:.6rem;overflow:auto}
code{background:#f6f3ee;padding:0 .2rem}blockquote{border-left:4px solid #e2a35b;margin-left:0;padding-left:1rem;color:#555}
table.inline{border-collapse:collapse}table.inline th,table.inline td{border:1px solid #ccc;padding:.25rem .6rem}
table.inline th{background:#f3e7d6}.leftalign{text-align:left}.centeralign{text-align:center}.rightalign{text-align:right}
a.wikilink2{color:#c00;border-bottom:1px dashed}em.u{font-style:normal;text-decoration:underline}
.mediacenter{display:block;margin:0 auto}.medialeft{float:left;margin-right:1rem}.mediaright{float:right;margin-left:1rem}
.footnotes{border-top:1px solid #ccc;margin-top:2rem;font-size:.9em}dl.file dt{font-family:monospace;font-weight:bold}";

fn main() {
    let mut args = std::env::args().skip(1);
    let mut file: Option<String> = None;
    let mut page = String::new();
    let mut standalone = false;
    let mut show_ast = false;

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                print!("{HELP}");
                return;
            }
            "-p" | "--page" => page = args.next().unwrap_or_default(),
            "-s" | "--standalone" => standalone = true,
            "--ast" => show_ast = true,
            a if a.starts_with('-') => {
                eprintln!("Unbekannte Option: {a}\n\n{HELP}");
                exit(2);
            }
            _ => file = Some(arg),
        }
    }

    let input = match &file {
        Some(path) => std::fs::read_to_string(path).unwrap_or_else(|e| {
            eprintln!("Fehler beim Lesen von {path}: {e}");
            exit(1);
        }),
        None => {
            let mut s = String::new();
            if let Err(e) = std::io::stdin().read_to_string(&mut s) {
                eprintln!("Fehler beim Lesen der Standardeingabe: {e}");
                exit(1);
            }
            s
        }
    };

    let doc = parse(&input);
    if show_ast {
        println!("{doc:#?}");
        return;
    }

    let body = HtmlRenderer::new(&DefaultResolver, &page).render(&doc);
    if standalone {
        let title = doc
            .blocks
            .iter()
            .find_map(|b| match b {
                Block::Heading { text, .. } => Some(text.as_str()),
                _ => None,
            })
            .unwrap_or("Wiki-Seite");
        print!(
            "<!DOCTYPE html>\n<html lang=\"de\">\n<head>\n<meta charset=\"utf-8\" />\n<title>{}</title>\n<style>\n{CSS}\n</style>\n</head>\n<body>\n{body}</body>\n</html>\n",
            escape(title)
        );
    } else {
        print!("{body}");
    }
}
