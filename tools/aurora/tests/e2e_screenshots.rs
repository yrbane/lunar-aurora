//! Test de bout en bout : la page d'exemple doit avoir exactement le même
//! rendu avec les sources (`@import` natifs) et avec le bundle minifié.
//!
//! Lancement : `cargo test -p aurora --test e2e_screenshots -- --ignored`
//! Le binaire Chromium se choisit avec la variable `CHROMIUM`.

mod common;

use aurora::css::{bundle, minify};
use aurora::serve::bind;
use common::repo_root;
use std::net::SocketAddr;
use std::path::Path;
use std::process::Command;

const SOURCE_LINK: &str = r#"href="../src/aurora.css""#;
const BUNDLE_LINK: &str = r#"href="../dist/aurora.min.css""#;
const MIN_SCREENSHOT_BYTES: usize = 10_000;

/// Capture `http://{addr}/target/e2e/{name}.html` et retourne le PNG.
fn capture(work: &Path, addr: SocketAddr, name: &str) -> Vec<u8> {
    let chromium = std::env::var("CHROMIUM").unwrap_or_else(|_| "chromium".to_string());
    let screenshot = work.join(format!("{name}.png"));
    let output = Command::new(&chromium)
        .arg("--headless")
        .arg("--disable-gpu")
        .arg("--hide-scrollbars")
        .arg("--force-prefers-reduced-motion")
        .arg("--window-size=1280,4000")
        .arg("--virtual-time-budget=5000")
        // Aucune requête ne sort de la machine : rendu reproductible.
        .arg("--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE 127.0.0.1")
        .arg(format!(
            "--user-data-dir={}",
            work.join(format!("profile-{name}")).display()
        ))
        .arg(format!("--screenshot={}", screenshot.display()))
        .arg(format!("http://{addr}/target/e2e/{name}.html"))
        .output()
        .unwrap_or_else(|e| panic!("impossible de lancer `{chromium}` : {e}"));
    std::fs::read(&screenshot).unwrap_or_else(|e| {
        panic!(
            "pas de capture pour {name} ({e}) :\n{}",
            String::from_utf8_lossy(&output.stderr)
        )
    })
}

/// Retire les éléments `<script>` : le test compare deux feuilles de style, et
/// sans script aucune transition déclenchée au chargement ne peut être saisie
/// en cours de route.
fn without_scripts(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(start) = rest.find("<script") {
        out.push_str(&rest[..start]);
        let end = rest[start..]
            .find("</script>")
            .expect("balise <script> non fermée");
        rest = &rest[start + end + "</script>".len()..];
    }
    out.push_str(rest);
    out
}

#[test]
#[ignore = "needs a local Chromium; run with --ignored"]
fn sources_and_bundle_render_identically() {
    let root = repo_root();
    let work = root.join("target/e2e");
    // Le dossier n'existe pas au premier lancement.
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work).unwrap();

    // Le bundle comparé est celui de `dist/` : c'est de là que `../fonts/` se résout.
    let css = minify(&bundle(&root.join("src/aurora.css")).unwrap().css);
    let committed = std::fs::read_to_string(root.join("dist/aurora.min.css")).unwrap();
    assert!(committed == css, "dist/aurora.min.css n'est pas à jour");

    let page = without_scripts(&std::fs::read_to_string(root.join("examples/index.html")).unwrap());
    assert_eq!(page.matches("<head>").count(), 1);
    assert_eq!(page.matches(SOURCE_LINK).count(), 1);
    let source_page = page.replacen("<head>", "<head><base href=\"/examples/\">", 1);
    let bundle_page = source_page.replace(SOURCE_LINK, BUNDLE_LINK);
    std::fs::write(work.join("source.html"), source_page).unwrap();
    std::fs::write(work.join("bundle.html"), bundle_page).unwrap();

    let server = bind(&root, 0).unwrap();
    let addr = server.local_addr();
    std::thread::spawn(move || server.run());

    let from_sources = capture(&work, addr, "source");
    let from_bundle = capture(&work, addr, "bundle");
    assert!(from_sources.len() > MIN_SCREENSHOT_BYTES);
    assert!(from_bundle.len() > MIN_SCREENSHOT_BYTES);
    assert!(
        from_sources == from_bundle,
        "les rendus diffèrent : comparer target/e2e/source.png et target/e2e/bundle.png"
    );
}
