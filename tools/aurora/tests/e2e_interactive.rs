//! Test de bout en bout des composants interactifs natifs : `<dialog>` piloté
//! par attributs et accordéon en `<details>`, exécutés dans Chromium.
//!
//! Lancement : `cargo test -p aurora --test e2e_interactive -- --ignored`
//! Le binaire Chromium se choisit avec la variable `CHROMIUM`.

mod common;

use aurora::serve::bind;
use common::repo_root;
use std::process::Command;

const PAGE: &str = r#"<!doctype html>
<html lang="fr">
<head>
<meta charset="utf-8">
<title>Composants interactifs</title>
<link rel="stylesheet" href="/dist/aurora.min.css">
</head>
<body>
<button id="open" type="button" commandfor="native" command="show-modal">Ouvrir</button>
<dialog id="native" class="la-modal" closedby="any">
    <form method="dialog"><button id="close">Fermer</button></form>
</dialog>

<button id="legacy-open" type="button" data-open-modal="legacy">Ouvrir</button>
<dialog id="legacy" class="la-modal">
    <button id="legacy-close" type="button" data-close-modal>Fermer</button>
</dialog>

<button id="fallback-open" type="button" commandfor="fallback" command="show-modal">Ouvrir</button>
<dialog id="fallback" class="la-modal" closedby="any" style="width: 200px; height: 100px">
    <button id="fallback-close" type="button" commandfor="fallback" command="close">Fermer</button>
</dialog>

<div class="la-accordion">
    <details id="one" class="la-accordion-item" name="faq"><summary>Un</summary><div class="la-accordion-body">1</div></details>
    <details id="two" class="la-accordion-item" name="faq"><summary>Deux</summary><div class="la-accordion-body">2</div></details>
</div>

<pre id="out"></pre>
<script type="module">
import LunarAurora from '/src/aurora.js';
import Modal from '/src/js/modal.js';

const $ = (id) => document.getElementById(id);
const overflow = () => getComputedStyle(document.documentElement).overflowY;
const result = {};
try {
    // 1. Aucun JavaScript : commande d'invocation, puis formulaire method="dialog".
    $('open').click();
    result.nativeOpens = $('native').open && $('native').matches(':modal');
    result.scrollLocked = overflow();
    $('close').click();
    result.nativeCloses = !$('native').open;
    result.scrollReleased = overflow();

    // 2. Attributs historiques data-open-modal / data-close-modal.
    $('legacy-open').click();
    result.legacyOpens = $('legacy').matches(':modal');
    $('legacy-close').click();
    result.legacyCloses = !$('legacy').open;

    // 3. Repli pour les navigateurs sans commandes ni closedby : le gestionnaire
    //    est appelé directement, sans passer par le navigateur.
    const none = { commands: false, closedBy: false };
    Modal.handleClick({ target: $('fallback-open') }, none);
    result.fallbackOpens = $('fallback').matches(':modal');
    const box = $('fallback').getBoundingClientRect();
    Modal.handleClick({ target: $('fallback'), clientX: box.left + 5, clientY: box.top + 5 }, none);
    result.insideClickKeepsOpen = $('fallback').open;
    Modal.handleClick({ target: $('fallback'), clientX: box.left - 5, clientY: box.top - 5 }, none);
    result.backdropClickCloses = !$('fallback').open;
    $('fallback').showModal();
    Modal.handleClick({ target: $('fallback-close') }, none);
    result.fallbackCloses = !$('fallback').open;

    // 4. Accordéon : <details name> exclusifs, sans module JavaScript.
    $('one').querySelector('summary').click();
    result.firstOpens = $('one').open;
    $('two').querySelector('summary').click();
    result.exclusive = $('two').open && !$('one').open;
    result.summaryDisplay = getComputedStyle($('one').querySelector('summary')).display;
    result.noAccordionModule = !('Accordion' in LunarAurora);
} catch (error) {
    result.error = String(error);
}
$('out').textContent = Object.entries(result).map(([key, value]) => `${key}=${value};`).join('');
</script>
</body>
</html>
"#;

#[test]
#[ignore = "needs a local Chromium; run with --ignored"]
fn native_dialog_and_details_work_in_the_browser() {
    let root = repo_root();
    let work = root.join("target/e2e-interactive");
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
        .arg(format!("http://{addr}/target/e2e-interactive/page.html"))
        .output()
        .unwrap_or_else(|e| panic!("impossible de lancer `{chromium}` : {e}"));
    let dom = String::from_utf8_lossy(&output.stdout);
    let report = dom
        .split("<pre id=\"out\">")
        .nth(1)
        .and_then(|rest| rest.split("</pre>").next())
        .unwrap_or_else(|| panic!("pas de rapport dans la page :\n{dom}"));

    for expected in [
        "nativeOpens=true;",
        "scrollLocked=hidden;",
        "nativeCloses=true;",
        "scrollReleased=auto;",
        "legacyOpens=true;",
        "legacyCloses=true;",
        "fallbackOpens=true;",
        "insideClickKeepsOpen=true;",
        "backdropClickCloses=true;",
        "fallbackCloses=true;",
        "firstOpens=true;",
        "exclusive=true;",
        "summaryDisplay=flex;",
        "noAccordionModule=true;",
    ] {
        assert!(report.contains(expected), "{expected} absent de : {report}");
    }
}
