//! Technische Dokumentation als Testseite: examples/ryouko-installation.txt
//! (Installationsanleitung für das fiktive Ryouko OS).

use std::fs;
use std::path::PathBuf;

use pumpkin_markup::ast::{Block, CodeKind};
use pumpkin_markup::{parse, DefaultResolver, HtmlRenderer};

const PAGE: &str = "doku:ryouko:installation";

fn source() -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/ryouko-installation.txt");
    fs::read_to_string(path).expect("Testseite fehlt")
}

fn html() -> String {
    HtmlRenderer::new(&DefaultResolver, PAGE).render(&parse(&source()))
}

#[test]
fn structure_counts() {
    let doc = parse(&source());
    let count = |f: &dyn Fn(&Block) -> bool| doc.blocks.iter().filter(|b| f(b)).count();

    let headings = count(&|b| matches!(b, Block::Heading { .. }));
    let code = count(&|b| matches!(b, Block::Code { kind: CodeKind::Code, .. }));
    let files = count(&|b| matches!(b, Block::Code { kind: CodeKind::File, .. }));
    let tables = count(&|b| matches!(b, Block::Table(_)));
    let quotes = count(&|b| matches!(b, Block::Quote(_)));

    assert_eq!(headings, 19, "Überschriften");
    assert_eq!(code, 19, "Code-Blöcke");
    assert_eq!(files, 4, "Datei-Blöcke");
    assert_eq!(tables, 5, "Tabellen");
    assert_eq!(quotes, 2, "Hinweis-Kästen");
}

#[test]
fn toc_links_point_to_existing_headings() {
    let html = html();
    for anchor in [
        "voraussetzungen",
        "installationsmedium_erstellen",
        "partitionierung",
        "basissystem_installieren",
        "system_konfigurieren",
        "bootloader",
        "fehlerbehebung",
    ] {
        assert!(html.contains(&format!("<a href=\"#{anchor}\"")), "Link #{anchor} fehlt");
        assert!(html.contains(&format!(" id=\"{anchor}\">")), "Überschrift #{anchor} fehlt");
    }
}

#[test]
fn code_and_files_stay_verbatim() {
    let html = html();
    let expect = [
        // Shell-Sonderzeichen werden escaped, aber nicht interpretiert
        "<pre class=\"code bash\">sudo dd if=ryouko-3.2.1-x86_64.iso of=/dev/sdX bs=4M status=progress oflag=sync</pre>",
        "ryo genfstab -U /mnt &gt;&gt; /mnt/etc/fstab",
        "UUID=$(blkid -s UUID -o value /dev/nvme0n1p2)",
        "rw&quot; \\\n  &gt; /boot/loader/entries/",
        "passwd                       # Root-Passwort",
        // Datei-Blöcke mit Dateiname und Sprache
        "<dt>/etc/ryouko/system.toml</dt>",
        "<pre class=\"file toml\">[locale]\nlang    = &quot;de_DE.UTF-8&quot;",
        "<dt>/etc/sudoers.d/wheel</dt>",
        "%wheel ALL=(ALL:ALL) ALL",
        "HOOKS=(base udev keyboard keymap consolefont block encrypt filesystems fsck)",
        // URLs in Code werden nicht verlinkt
        "wget https://downloads.ryouko-os.example/3.2/SHA256SUMS</pre>",
    ];
    for e in expect {
        assert!(html.contains(e), "Erwartet: {e}");
    }
    assert!(!html.contains("<a href=\"https://downloads.ryouko-os.example/3.2/SHA256SUMS\""));
}

#[test]
fn links_tables_and_notes() {
    let html = html();
    let expect = [
        // relative Links im Namespace doku:ryouko
        "<a href=\"/doku/ryouko/installer\" class=\"wikilink1\" title=\"doku:ryouko:installer\">Grafischer Installer</a>",
        "<a href=\"/doku/ryouko/erste_schritte\" class=\"wikilink1\" title=\"doku:ryouko:erste_schritte\">erste_schritte</a>",
        "<a href=\"/doku/start\"",
        "<a href=\"/doku/ryouko/changelog#3_2_1\"",
        "<a href=\"/team/doku\"",
        // extern und Mail
        "<a href=\"https://downloads.ryouko-os.example/3.2/\" class=\"urlextern\" rel=\"nofollow ugc\">downloads.ryouko-os.example</a>",
        "href=\"mailto:support@ryouko-os.example\"",
        // Tabellen
        "<th class=\"leftalign\">Komponente</th>",
        "<td class=\"centeralign\">1 GiB</td>",
        "<td class=\"rightalign\">1,2 GB</td>",
        "<td><code>/dev/nvme0n1p1</code></td>",
        "BIOS/Legacy <strong>nicht</strong> unterstützt",
        // Hinweis-Kästen, Hochstellung, Fußnote mit Link, Zeilenumbruch
        "<blockquote>\n<p><strong>Achtung:</strong>",
        "2<sup>128</sup>",
        "aus der <a href=\"/doku/ryouko/spiegel\" class=\"wikilink1\" title=\"doku:ryouko:spiegel\">Spiegelliste</a> wählen.</div>",
        "nach der Passphrase.<br />",
        // Bild
        "src=\"/_media/ryouko/kagami_bootmenu.png\" class=\"media medialeft\"",
    ];
    for e in expect {
        assert!(html.contains(e), "Erwartet: {e}");
    }
}
