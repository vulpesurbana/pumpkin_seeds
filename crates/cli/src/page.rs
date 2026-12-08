//! HTML-Seitenvorlage mit Light/Dark-Umschalter.
//!
//! * Ohne gespeicherte Wahl folgt die Seite der Systemeinstellung
//!   (`prefers-color-scheme`).
//! * Der Knopf oben rechts schaltet um; die Wahl wird im Browser
//!   (`localStorage`) gespeichert.
//! * Ein kleines Skript im `<head>` setzt das Theme, bevor die Seite
//!   gezeichnet wird – so blitzt beim Laden nichts hell auf.
//!
//! Wird später vom Webserver (`crates/server`) wiederverwendet.

use pumpkin_markup::html::escape;

/// Helles Theme (Standard).
const LIGHT_VARS: &str = "color-scheme:light;
  --bg:#fffdf9;--fg:#222;--muted:#555;--heading:#7a3e00;--heading-glow:none;
  --link:#0b5cad;--link-missing:#c00;--code-bg:#f6f3ee;--code-border:#e2d9cc;--code-glow:none;
  --border:#ccc;--th-bg:#f3e7d6;--accent:#e2a35b;--btn-bg:#f3e7d6;--btn-fg:#5a2e00;
  --selection:#f3d3a8;";

/// Dunkles Theme im Cyberpunk-Stil: Onyx-Schwarz, Neon-Orange, Cyan, Magenta.
const DARK_VARS: &str = "color-scheme:dark;
  --bg:#0b0c0d;--fg:#d7dde3;--muted:#8b97a3;
  --heading:#ff7a00;--heading-glow:0 0 6px rgba(255,122,0,.55),0 0 20px rgba(255,122,0,.25);
  --link:#00e5ff;--link-missing:#ff2bd6;
  --code-bg:#111315;--code-border:#23282d;--code-glow:inset 3px 0 0 #00e5ff;
  --border:#2a2f35;--th-bg:#16191c;--accent:#ff7a00;--btn-bg:#111315;--btn-fg:#ff7a00;
  --selection:rgba(0,229,255,.3);";

/// Layout und Elemente – nutzen nur Variablen, gelten für beide Themes.
const BASE_CSS: &str = r#"body{font-family:system-ui,sans-serif;max-width:52rem;margin:2rem auto;padding:0 1rem;line-height:1.55;
  background:var(--bg);color:var(--fg);transition:background .2s,color .2s}
::selection{background:var(--selection)}
h1,h2,h3,h4,h5{color:var(--heading);text-shadow:var(--heading-glow);letter-spacing:.02em}
h1{border-bottom:1px solid var(--accent);padding-bottom:.3rem}
a{color:var(--link)}
a.wikilink2{color:var(--link-missing);border-bottom:1px dashed}
pre{background:var(--code-bg);border:1px solid var(--code-border);box-shadow:var(--code-glow);padding:.6rem;overflow:auto}
code{background:var(--code-bg);padding:0 .2rem}
blockquote{border-left:4px solid var(--accent);margin-left:0;padding-left:1rem;color:var(--muted)}
table.inline{border-collapse:collapse}
table.inline th,table.inline td{border:1px solid var(--border);padding:.25rem .6rem}
table.inline th{background:var(--th-bg)}
.leftalign{text-align:left}.centeralign{text-align:center}.rightalign{text-align:right}
em.u{font-style:normal;text-decoration:underline}
.mediacenter{display:block;margin:0 auto}.medialeft{float:left;margin-right:1rem}.mediaright{float:right;margin-left:1rem}
.footnotes{border-top:1px solid var(--border);margin-top:2rem;font-size:.9em}
dl.file dt{font-family:monospace;font-weight:bold}
#theme-toggle{position:fixed;top:1rem;right:1rem;display:flex;align-items:center;gap:.4rem;
  padding:.4rem .75rem;border:1px solid var(--border);border-radius:999px;cursor:pointer;
  background:var(--btn-bg);color:var(--btn-fg);font:inherit;font-size:.9rem}
#theme-toggle:hover{border-color:var(--accent)}
#theme-toggle:focus-visible{outline:2px solid var(--accent);outline-offset:2px}"#;

/// Läuft im `<head>`, bevor die Seite gezeichnet wird.
const THEME_INIT: &str = r#"(function(){try{var t=localStorage.getItem("pumpkin-theme");
if(t==="light"||t==="dark"){document.documentElement.setAttribute("data-theme",t);}}catch(e){}})();"#;

/// Knopf-Logik: aktuelles Theme ermitteln, umschalten, speichern, Beschriftung anpassen.
const THEME_TOGGLE: &str = r#"(function(){
var root=document.documentElement,btn=document.getElementById("theme-toggle");
var media=window.matchMedia?window.matchMedia("(prefers-color-scheme: dark)"):null;
function current(){var t=root.getAttribute("data-theme");if(t)return t;return media&&media.matches?"dark":"light";}
function label(){var dark=current()==="dark";
  btn.textContent=dark?"☀️ Hell":"🌙 Dunkel";
  btn.setAttribute("aria-label",dark?"Zum hellen Modus wechseln":"Zum dunklen Modus wechseln");
  btn.setAttribute("aria-pressed",dark?"true":"false");}
btn.addEventListener("click",function(){var next=current()==="dark"?"light":"dark";
  root.setAttribute("data-theme",next);try{localStorage.setItem("pumpkin-theme",next);}catch(e){}label();});
if(media&&media.addEventListener){media.addEventListener("change",label);}
label();})();"#;

/// Verpackt gerendertes Wiki-HTML in eine komplette Seite.
pub fn standalone(title: &str, body: &str) -> String {
    // Dunkle Farben greifen bei Klick (data-theme) oder per Systemeinstellung,
    // solange nicht ausdrücklich „hell“ gewählt wurde.
    let css = format!(
        ":root{{{LIGHT_VARS}}}\n:root[data-theme=\"dark\"]{{{DARK_VARS}}}\n\
@media (prefers-color-scheme:dark){{:root:not([data-theme=\"light\"]){{{DARK_VARS}}}}}\n{BASE_CSS}"
    );
    format!(
        "<!DOCTYPE html>\n<html lang=\"de\">\n<head>\n<meta charset=\"utf-8\" />\n\
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\" />\n\
<title>{title}</title>\n<script>{THEME_INIT}</script>\n<style>\n{css}\n</style>\n</head>\n<body>\n\
<button id=\"theme-toggle\" type=\"button\">Theme</button>\n\
<main>\n{body}</main>\n<script>{THEME_TOGGLE}</script>\n</body>\n</html>\n",
        title = escape(title)
    )
}

#[cfg(test)]
mod tests {
    use super::standalone;

    #[test]
    fn page_contains_toggle_and_both_themes() {
        let html = standalone("<Titel>", "<p>x</p>\n");
        assert!(html.contains("<title>&lt;Titel&gt;</title>"));
        assert!(html.contains("id=\"theme-toggle\""));
        assert!(html.contains(":root[data-theme=\"dark\"]"));
        assert!(html.contains("prefers-color-scheme:dark"));
        assert!(html.contains("localStorage"));
        // Theme wird vor dem Stylesheet gesetzt (kein helles Aufblitzen)
        assert!(html.find("pumpkin-theme").unwrap() < html.find("<style>").unwrap());
    }
}
