//! Test de bout en bout des contrastes : les textes posés sur la couleur
//! primaire, et la couleur primaire employée comme texte, atteignent le niveau
//! AA des WCAG (4,5 pour 1) en clair comme en sombre, mesurés dans Chromium.
//!
//! Lancement : `cargo test -p aurora --test e2e_contrast -- --ignored`
//! Le binaire Chromium se choisit avec la variable `CHROMIUM`.

mod common;

use aurora::serve::bind;
use common::repo_root;
use std::process::Command;

/// Contraste minimal d'un texte courant, niveau AA.
const MINIMUM: f64 = 4.5;

const PAGE: &str = r##"<!doctype html>
<html lang="fr">
<head>
<meta charset="utf-8">
<title>Contrastes</title>
<script>document.documentElement.dataset.theme = new URLSearchParams(location.search).get('theme');</script>
<link rel="stylesheet" href="/src/aurora.css">
</head>
<body>
<div class="la-prose"><p><a href="#" data-check="link">Lien</a> et <code data-check="code">code</code></p></div>
<button class="la-btn" data-check="button">Bouton</button>
<button class="la-btn" style="--_bg: var(--la-primary-dark)" data-check="button-hover">Bouton survolé</button>
<button class="la-btn" style="--_bg: var(--la-primary-light)" data-check="button-light">Bouton clair</button>
<button class="la-btn secondary" data-check="button-secondary">Secondaire</button>
<button class="la-btn success" data-check="button-success">Succès</button>
<button class="la-btn error" data-check="button-error">Erreur</button>
<button class="la-btn accent" data-check="button-accent">Accent</button>
<button class="la-btn warning" data-check="button-warning">Alerte</button>
<span class="la-badge solid" data-check="badge">Badge</span>
<nav class="la-pagination" aria-label="Pagination"><a href="#" aria-current="page" data-check="pagination">1</a></nav>
<pre id="out"></pre>
<script type="module">
const canvas = document.createElement('canvas');
canvas.width = canvas.height = 1;
const context = canvas.getContext('2d');
// Peindre la couleur la ramène en sRGB, quel que soit son format.
const rgba = (color) => {
    context.clearRect(0, 0, 1, 1);
    context.fillStyle = color;
    context.fillRect(0, 0, 1, 1);
    return [...context.getImageData(0, 0, 1, 1).data];
};
const luminance = (color) => {
    const [red, green, blue] = color.slice(0, 3).map((value) => {
        const channel = value / 255;
        return channel <= 0.04045 ? channel / 12.92 : ((channel + 0.055) / 1.055) ** 2.4;
    });
    return 0.2126 * red + 0.7152 * green + 0.0722 * blue;
};
// Fond de l'élément, ou du premier ancêtre qui en a un.
const background = (element) => {
    for (let node = element; node; node = node.parentElement) {
        const color = rgba(getComputedStyle(node).backgroundColor);
        if (color[3] === 255) {
            return color;
        }
    }
    throw new Error('aucun fond opaque');
};
let report = '';
try {
    for (const element of document.querySelectorAll('[data-check]')) {
        const [light, dark] = [luminance(rgba(getComputedStyle(element).color)), luminance(background(element))]
            .sort((a, b) => b - a);
        report += `${element.dataset.check}=${((light + 0.05) / (dark + 0.05)).toFixed(2)};`;
    }
} catch (error) {
    report = `error=${error};`;
}
document.getElementById('out').textContent = report;
</script>
</body>
</html>
"##;

/// Contrastes mesurés sous un thème, sous la forme `nom=rapport;`.
fn measured(theme: &str) -> String {
    let root = repo_root();
    let work = root.join("target/e2e-contrast");
    std::fs::create_dir_all(&work).unwrap();
    std::fs::write(work.join("page.html"), PAGE).unwrap();

    let server = bind(&root, 0).unwrap();
    let addr = server.local_addr();
    std::thread::spawn(move || server.run());

    let chromium = std::env::var("CHROMIUM").unwrap_or_else(|_| "chromium".to_string());
    let output = Command::new(&chromium)
        .arg("--headless")
        .arg("--disable-gpu")
        .arg("--virtual-time-budget=5000")
        .arg("--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE 127.0.0.1")
        .arg("--dump-dom")
        .arg(format!(
            "http://{addr}/target/e2e-contrast/page.html?theme={theme}"
        ))
        .output()
        .unwrap_or_else(|e| panic!("impossible de lancer `{chromium}` : {e}"));
    let dom = String::from_utf8_lossy(&output.stdout);
    dom.split("<pre id=\"out\">")
        .nth(1)
        .and_then(|rest| rest.split("</pre>").next())
        .unwrap_or_else(|| panic!("pas de rapport dans la page :\n{dom}"))
        .to_string()
}

#[test]
#[ignore = "needs a local Chromium; run with --ignored"]
fn primary_color_pairs_reach_aa_contrast_in_both_schemes() {
    let mut failures = Vec::new();
    for theme in ["light", "dark"] {
        let report = measured(theme);
        for name in [
            "link",
            "code",
            "button",
            "button-hover",
            "button-light",
            "button-secondary",
            "button-success",
            "button-error",
            "button-accent",
            "button-warning",
            "badge",
            "pagination",
        ] {
            let ratio: f64 = report
                .split(';')
                .find_map(|entry| entry.strip_prefix(&format!("{name}=")))
                .unwrap_or_else(|| panic!("{name} absent du rapport {theme} : {report}"))
                .parse()
                .unwrap();
            if ratio < MINIMUM {
                failures.push(format!("{theme} {name} : {ratio}"));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "contrastes sous {MINIMUM} : {failures:?}"
    );
}
