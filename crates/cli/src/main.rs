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
use pumpkin_markup::{parse, DefaultResolver, HtmlRenderer};

const HELP: &str = "pumpkin – DokuWiki-Text nach HTML

Aufruf: pumpkin [DATEI] [OPTIONEN]
Ohne DATEI wird von der Standardeingabe gelesen.

Optionen:
  -p, --page ID      Seiten-ID für relative Links (z. B. projekte:start)
  -s, --standalone   Komplette HTML-Seite mit Stylesheet und Hell/Dunkel-Umschalter
      --ast          Syntaxbaum statt HTML ausgeben (zum Debuggen)
  -h, --help         Diese Hilfe
";

mod page;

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
        print!("{}", page::standalone(title, &body));
    } else {
        print!("{body}");
    }
}
