//! Contrôle d'un site construit : liens, ancres, ressources, bases de chaque page.

mod common;

use aurora::check::check;
use common::{fixture, repo_root, run_cli};

/// Page complète et valide autour de `body`.
fn page(body: &str) -> String {
    format!(
        "<!doctype html>\n<html lang=\"fr\">\n<head>\n<meta charset=\"utf-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <title>Page</title>\n</head>\n<body>\n{body}\n</body>\n</html>\n"
    )
}

/// Problèmes d'un site de test, sous la forme `fichier:ligne: message`.
fn problems(files: &[(&str, &str)]) -> Vec<String> {
    let dir = fixture("check", files);
    let report = check(&dir).unwrap();
    report
        .problems
        .iter()
        .map(|p| p.to_string().replace(&format!("{}/", dir.display()), ""))
        .collect()
}

#[test]
fn a_valid_site_has_no_problem() {
    let dir = fixture(
        "check",
        &[
            (
                "index.html",
                &page(
                    "<h1 id=\"haut\">A</h1>\n<a href=\"guide/start.html#etape\">x</a>\n\
                     <a href=\"guide/\">dossier</a> <a href=\"#haut\">haut</a> <a href=\"#\">rien</a>\n\
                     <a href=\"https://example.org/\">externe</a> <a href=\"mailto:a@example.org\">m</a>\n\
                     <img src=\"img/a%20b.png?v=2\" alt=\"\">\n<link rel=\"stylesheet\" href=\"/css/site.css\">",
                ),
            ),
            (
                "guide/start.html",
                &page("<h2 id=\"etape\">B</h2><a href=\"../index.html\">retour</a>"),
            ),
            (
                "guide/index.html",
                &page("<a name=\"vieux\"></a><a href=\"#vieux\">v</a>"),
            ),
            ("img/a b.png", "x"),
            ("css/site.css", "x"),
        ],
    );
    let report = check(&dir).unwrap();
    assert_eq!(
        report
            .problems
            .iter()
            .map(|p| p.to_string())
            .collect::<Vec<_>>(),
        Vec::<String>::new()
    );
    assert_eq!(report.pages, 3);
}

#[test]
fn broken_links_and_resources_are_reported_with_their_line() {
    assert_eq!(
        problems(&[(
            "index.html",
            &page(
                "<a href=\"absent.html\">x</a>\n<img src=\"img/rien.png\" alt=\"\">\n<script src=\"/js/app.js\"></script>"
            ),
        )]),
        [
            "index.html:9: broken link: absent.html",
            "index.html:10: broken link: img/rien.png",
            "index.html:11: broken link: /js/app.js",
        ]
    );
}

#[test]
fn missing_anchors_are_reported() {
    assert_eq!(
        problems(&[
            (
                "index.html",
                &page(
                    "<a href=\"#nulle-part\">x</a>\n<a href=\"b.html#absent\">y</a>\n<a href=\"b.html#ok\">z</a>"
                ),
            ),
            ("b.html", &page("<p id=\"ok\">b</p>")),
        ]),
        [
            "index.html:9: missing anchor: #nulle-part",
            "index.html:10: missing anchor: b.html#absent",
        ]
    );
}

#[test]
fn page_basics_are_required() {
    assert_eq!(
        problems(&[(
            "index.html",
            "<html>\n<head><title> </title></head>\n<body><p>x</p></body>\n</html>\n"
        )]),
        [
            "index.html:1: <html> has no lang attribute",
            "index.html:1: missing <meta charset>",
            "index.html:1: missing <meta name=\"viewport\">",
            "index.html:2: <title> is empty",
        ]
    );
    assert_eq!(
        problems(&[("vide.html", "<p>fragment</p>\n")]),
        [
            "vide.html:1: missing <html> element",
            "vide.html:1: missing <meta charset>",
            "vide.html:1: missing <meta name=\"viewport\">",
            "vide.html:1: missing <title>",
        ]
    );
}

#[test]
fn images_need_an_alt_attribute() {
    assert_eq!(
        problems(&[
            (
                "index.html",
                &page(
                    "<img src=\"a.png\">\n<img src=\"a.png\" alt=\"\">\n<IMG SRC='a.png' ALT='A'>"
                )
            ),
            ("a.png", "x"),
        ]),
        ["index.html:9: <img> has no alt attribute"]
    );
}

#[test]
fn duplicate_ids_are_reported() {
    assert_eq!(
        problems(&[(
            "index.html",
            &page("<p id=\"a\">1</p>\n<p id=\"b\">2</p>\n<p id=\"a\">3</p>")
        )]),
        ["index.html:11: duplicate id: a (first at line 9)"]
    );
}

#[test]
fn third_party_resources_are_reported_but_not_outgoing_links() {
    assert_eq!(
        problems(&[(
            "index.html",
            &page(
                "<a href=\"https://example.org\">lien</a>\n<link rel=\"canonical\" href=\"https://example.org/\">\n\
                 <script src=\"https://cdn.example/x.js\"></script>\n<link rel=\"stylesheet\" href=\"//fonts.example/css\">\n\
                 <img src=\"http://example.org/a.png\" alt=\"\">\n<iframe src=\"https://video.example/1\"></iframe>",
            ),
        )]),
        [
            "index.html:11: third-party resource: https://cdn.example/x.js",
            "index.html:12: third-party resource: //fonts.example/css",
            "index.html:13: third-party resource: http://example.org/a.png",
            "index.html:14: third-party resource: https://video.example/1",
        ]
    );
}

#[test]
fn comments_scripts_styles_and_code_samples_are_not_markup() {
    assert_eq!(
        problems(&[(
            "index.html",
            &page(
                "<!-- <a href=\"absent.html\">x</a> -->\n<script>const s = '<img src=\"x.png\">';</script>\n\
                 <style>a::after { content: '<img src=\"y.png\">'; }</style>\n\
                 <pre><code>&lt;a href=\"absent.html\"&gt;</code></pre>\n<p title=\"a > b\" id=\"z\">t</p><a href=\"#z\">z</a>",
            ),
        )]),
        Vec::<String>::new()
    );
}

#[test]
fn entities_in_urls_are_decoded() {
    assert_eq!(
        problems(&[
            ("index.html", &page("<a href=\"a&amp;b.html\">x</a>")),
            ("a&b.html", &page("")),
        ]),
        Vec::<String>::new()
    );
}

#[test]
fn hidden_files_are_ignored_and_a_missing_directory_is_an_error() {
    assert_eq!(
        problems(&[("index.html", &page("")), (".cache/x.html", "<p>")]),
        Vec::<String>::new()
    );
    assert!(check(&fixture("check", &[]).join("absent")).is_err());
}

#[test]
fn cli_lists_problems_and_fails() {
    let dir = fixture(
        "check",
        &[("index.html", &page("<a href=\"x.html\">x</a>"))],
    );
    let (code, stdout, stderr) = run_cli(&["check", dir.to_str().unwrap()]);
    assert_eq!(code, 1);
    assert!(
        stdout.contains("index.html:9: broken link: x.html"),
        "{stdout}"
    );
    assert_eq!(stderr, "error: 1 problem in 1 page\n");
}

#[test]
fn cli_succeeds_on_a_valid_site() {
    let dir = fixture("check", &[("index.html", &page("")), ("b.html", &page(""))]);
    let (code, stdout, stderr) = run_cli(&["check", dir.to_str().unwrap()]);
    assert_eq!((code, stderr.as_str()), (0, ""));
    assert!(
        stdout.ends_with("2 pages checked, no problem\n"),
        "{stdout}"
    );
    assert_eq!(run_cli(&["check"]).0, 2);
}

/// La documentation du dépôt, une fois construite à sa place (`site/`, à côté de
/// `dist/` et `src/`), passe le contrôle.
#[test]
fn real_documentation_passes_the_check() {
    let root = repo_root();
    let out = root.join("target/check-docs/site");
    // Même profondeur que `site/` : les liens `../dist/…` restent valables.
    std::fs::create_dir_all(&out).unwrap();
    for shared in ["dist", "src", "fonts"] {
        let link = root.join("target/check-docs").join(shared);
        if !link.exists() {
            std::os::unix::fs::symlink(root.join(shared), &link).unwrap();
        }
    }
    aurora::site::build(&root.join("docs"), &out).unwrap();
    let report = check(&out).unwrap();
    let problems: Vec<String> = report.problems.iter().map(|p| p.to_string()).collect();
    assert_eq!(problems, Vec::<String>::new());
    assert!(report.pages >= 11);
}

/// Les pages d'exemple du dépôt passent le contrôle.
#[test]
fn real_examples_pass_the_check() {
    let report = check(&repo_root().join("examples")).unwrap();
    let problems: Vec<String> = report.problems.iter().map(|p| p.to_string()).collect();
    assert_eq!(problems, Vec::<String>::new());
    assert!(report.pages >= 5);
}
