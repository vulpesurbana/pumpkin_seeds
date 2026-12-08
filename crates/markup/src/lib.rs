//! # pumpkin-markup
//!
//! Parser und HTML-Renderer für die DokuWiki-Syntax.
//!
//! ```
//! let html = pumpkin_markup::to_html("====== Hallo ======\nDas ist **fett**.");
//! assert!(html.contains("<h1 id=\"hallo\">Hallo</h1>"));
//! assert!(html.contains("<strong>fett</strong>"));
//! ```
//!
//! Ablauf: Text → [`parse`] → [`ast::Document`] → [`HtmlRenderer`] → HTML.

pub mod ast;
mod block;
pub mod html;
pub mod id;
mod inline;

pub use block::parse;
pub use html::{DefaultResolver, HtmlRenderer, Resolver};

/// Kurzform: Text direkt nach HTML, mit Standard-URLs, Seite im Wurzel-Namespace.
pub fn to_html(input: &str) -> String {
    let doc = parse(input);
    HtmlRenderer::new(&DefaultResolver, "").render(&doc)
}
