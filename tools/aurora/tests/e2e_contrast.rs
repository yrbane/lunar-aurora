//! Test de bout en bout des contrastes : sous chaque thème du framework, les
//! textes courants, les liens, les boutons, les badges et la pagination
//! atteignent le niveau AA des WCAG (4,5 pour 1), au repos comme au survol,
//! que le système soit en clair ou en sombre. Mesuré dans Chromium.
//!
//! Lancement : `cargo test -p aurora --test e2e_contrast -- --ignored`
//! Le binaire Chromium se choisit avec la variable `CHROMIUM`.
//!
//! La page charge `dist/aurora.min.css`, dont `:hover` est réécrit en classe
//! `.is-hover` : le survol se simule ainsi sans piloter la souris. Les thèmes
//! sont lus dans la feuille de style ; un thème ajouté est mesuré d'office.

mod common;

use aurora::serve::bind;
use common::repo_root;
use std::process::Command;

/// Nombre de valeurs de `data-theme` livrées ; un thème de plus fait monter ce plancher.
const THEMES: usize = 30;

const PAGE: &str = r##"<!doctype html>
<html lang="fr">
<head>
<meta charset="utf-8">
<title>Contrastes</title>
</head>
<body>
<p data-check="text">Texte courant</p>
<p class="la-text-muted" data-check="text-muted">Texte atténué</p>
<div class="la-prose"><p><a href="#" data-check="link">Lien</a> et <code data-check="code">code</code></p></div>
<button class="la-btn" data-check="button">Bouton</button>
<button class="la-btn secondary" data-check="button-secondary">Secondaire</button>
<button class="la-btn accent" data-check="button-accent">Accent</button>
<button class="la-btn success" data-check="button-success">Succès</button>
<button class="la-btn warning" data-check="button-warning">Alerte</button>
<button class="la-btn error" data-check="button-error">Erreur</button>
<button class="la-btn outline" data-check="button-outline">Contour</button>
<button class="la-btn outline secondary" data-check="button-outline-secondary">Contour secondaire</button>
<button class="la-btn ghost" data-check="button-ghost">Discret</button>
<button class="la-btn link" data-check="button-link">Lien</button>
<button class="la-btn soft" data-check="button-soft">Doux</button>
<button class="la-btn soft secondary" data-check="button-soft-secondary">Doux</button>
<button class="la-btn soft success" data-check="button-soft-success">Doux</button>
<button class="la-btn soft warning" data-check="button-soft-warning">Doux</button>
<button class="la-btn soft error" data-check="button-soft-error">Doux</button>
<a href="#" class="la-tag" data-check="tag">Étiquette</a>
<p class="la-text-primary" data-check="text-primary">Texte coloré</p>
<p class="la-text-secondary-color" data-check="text-secondary">Texte coloré</p>
<p class="la-text-accent" data-check="text-accent">Texte coloré</p>
<p class="la-text-success" data-check="text-success">Texte coloré</p>
<p class="la-text-warning" data-check="text-warning">Texte coloré</p>
<p class="la-text-error" data-check="text-error">Texte coloré</p>
<a href="#" class="la-badge" data-check="badge">Badge</a>
<span class="la-badge secondary" data-check="badge-secondary">Badge</span>
<span class="la-badge success" data-check="badge-success">Badge</span>
<span class="la-badge warning" data-check="badge-warning">Badge</span>
<span class="la-badge error" data-check="badge-error">Badge</span>
<span class="la-badge muted" data-check="badge-muted">Badge</span>
<span class="la-badge solid" data-check="badge-solid">Badge</span>
<span class="la-badge solid secondary" data-check="badge-solid-secondary">Badge</span>
<span class="la-badge solid success" data-check="badge-solid-success">Badge</span>
<span class="la-badge solid warning" data-check="badge-solid-warning">Badge</span>
<span class="la-badge solid error" data-check="badge-solid-error">Badge</span>
<nav class="la-pagination" aria-label="Pagination">
<a href="#" data-check="pagination-link">2</a>
<a href="#" aria-current="page" data-check="pagination-current">1</a>
</nav>
<section data-theme="ocean"><p class="la-text-primary" id="nested">Thème posé sur un bloc</p></section>
<pre id="out"></pre>
<script type="module">
const MINIMUM = 4.5;
const canvas = document.createElement('canvas');
canvas.width = canvas.height = 1;
const context = canvas.getContext('2d', { willReadFrequently: true });
const cache = new Map();
// Peindre la couleur la ramène en sRGB, quel que soit son format.
const rgba = (color) => {
    if (!cache.has(color)) {
        context.clearRect(0, 0, 1, 1);
        context.fillStyle = color;
        context.fillRect(0, 0, 1, 1);
        const [red, green, blue, alpha] = context.getImageData(0, 0, 1, 1).data;
        cache.set(color, [red, green, blue, alpha / 255]);
    }
    return cache.get(color);
};
// Pose une couleur, éventuellement translucide, sur un fond opaque.
const over = (top, bottom) => [0, 1, 2].map((i) => top[i] * top[3] + bottom[i] * (1 - top[3])).concat(1);
const luminance = (color) => {
    const [red, green, blue] = color.slice(0, 3).map((value) => {
        const channel = value / 255;
        return channel <= 0.04045 ? channel / 12.92 : ((channel + 0.055) / 1.055) ** 2.4;
    });
    return 0.2126 * red + 0.7152 * green + 0.0722 * blue;
};
// Contraste du texte d'un élément avec le fond affiché derrière lui ;
// `null` si ce fond est une image ou n'est jamais opaque.
const contrast = (element) => {
    const layers = [];
    let opaque = false;
    for (let node = element; node && !opaque; node = node.parentElement) {
        const style = getComputedStyle(node);
        if (style.backgroundImage !== 'none') {
            return null;
        }
        const layer = rgba(style.backgroundColor);
        if (layer[3] > 0) {
            layers.push(layer);
            opaque = layer[3] === 1;
        }
    }
    if (!opaque) {
        return null;
    }
    const background = layers.reduceRight((below, layer) => over(layer, below));
    const text = over(rgba(getComputedStyle(element).color), background);
    const [light, dark] = [luminance(text), luminance(background)].sort((a, b) => b - a);
    return (light + 0.05) / (dark + 0.05);
};

let report = '';
try {
    const css = await (await fetch('/dist/aurora.min.css')).text();
    const style = document.createElement('style');
    // « (hover:hover) » est une requête média, pas un survol : on la laisse intacte.
    style.textContent = css.replace(/(?<!\(hover):hover/g, '.is-hover')
        + '*, *::before, *::after { transition: none !important; animation: none !important; }';
    document.head.append(style);

    const themes = [...new Set([...css.matchAll(/data-theme="?([a-z0-9-]+)"?\]/g)].map((match) => match[1]))];
    const elements = [...document.querySelectorAll('[data-check]')];
    let measures = 0;
    for (const theme of themes) {
        document.documentElement.dataset.theme = theme;
        for (const element of elements) {
            for (const state of ['rest', 'hover']) {
                element.classList.toggle('is-hover', state === 'hover');
                const ratio = contrast(element);
                measures += 1;
                if (ratio === null || ratio < MINIMUM) {
                    report += `${theme} ${element.dataset.check} ${state}=${ratio === null ? 'fond non mesurable' : ratio.toFixed(2)};`;
                }
            }
            element.classList.remove('is-hover');
        }
    }
    // Un thème posé sur un bloc recalcule ses couleurs de texte : celle du bloc « ocean »
    // ne dépend pas du thème de la page (les deux pages comparées suivent le système).
    const nested = (theme) => {
        document.documentElement.dataset.theme = theme;
        return getComputedStyle(document.getElementById('nested')).color;
    };
    const same = nested('ocean') === nested('forest');
    report = `themes=${themes.length};measures=${measures};nested=${same ? 'same' : 'differs'};${report}`;
} catch (error) {
    report = `error=${error};`;
}
document.getElementById('out').textContent = report;
</script>
</body>
</html>
"##;

/// Rapport de la page sous un système clair (`light`) ou sombre (`dark`) :
/// `themes=N;measures=M;` puis une entrée `thème élément état=rapport;` par
/// contraste insuffisant.
fn measured(scheme: &str) -> String {
    let root = repo_root();
    let work = root.join("target/e2e-contrast");
    std::fs::create_dir_all(&work).unwrap();
    std::fs::write(work.join("page.html"), PAGE).unwrap();

    let server = bind(&root, 0).unwrap();
    let addr = server.local_addr();
    std::thread::spawn(move || server.run());

    let chromium = std::env::var("CHROMIUM").unwrap_or_else(|_| "chromium".to_string());
    let mut command = Command::new(&chromium);
    command
        .arg("--headless")
        .arg("--disable-gpu")
        .arg("--virtual-time-budget=20000")
        .arg("--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE 127.0.0.1");
    if scheme == "dark" {
        command.arg("--blink-settings=preferredColorScheme=0");
    }
    let output = command
        .arg("--dump-dom")
        .arg(format!("http://{addr}/target/e2e-contrast/page.html"))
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
fn every_theme_reaches_aa_contrast_at_rest_and_on_hover() {
    let mut failures = Vec::new();
    for scheme in ["light", "dark"] {
        let report = measured(scheme);
        let mut entries = report.split(';').filter(|entry| !entry.is_empty());
        let count = |entry: Option<&str>, name: &str| -> usize {
            entry
                .and_then(|entry| entry.strip_prefix(name))
                .unwrap_or_else(|| panic!("{name} absent du rapport {scheme} : {report}"))
                .parse()
                .unwrap()
        };
        let themes = count(entries.next(), "themes=");
        let measures = count(entries.next(), "measures=");
        assert!(
            themes >= THEMES,
            "{themes} thèmes mesurés, {THEMES} attendus"
        );
        assert_eq!(measures % (themes * 2), 0, "mesures incomplètes : {report}");
        assert_eq!(
            entries.next(),
            Some("nested=same"),
            "un thème posé sur un bloc garde les couleurs de texte de la page ({scheme})"
        );
        failures.extend(entries.map(|entry| format!("système {scheme} : {entry}")));
    }
    assert!(
        failures.is_empty(),
        "{} contrastes insuffisants :\n{}",
        failures.len(),
        failures.join("\n")
    );
}
