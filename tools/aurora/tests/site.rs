//! Générateur de site : pages Markdown et HTML, gabarits, fragments, fichiers copiés.

mod common;

use aurora::site::build;
use common::{fixture, repo_root, run_cli};
use std::path::Path;

const LAYOUT: &str = "<!doctype html>\n<title>{{ title }}</title>\n<link rel=\"stylesheet\" href=\"{{ root }}site.css\">\n{{> nav }}\n<main>\n{{ content }}</main>\n";
const NAV: &str = "<nav><a href=\"{{ root }}index.html\">Accueil</a></nav>";

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// Construit un site de test et retourne son dossier de sortie.
fn built(files: &[(&str, &str)]) -> std::path::PathBuf {
    let dir = fixture("site", files);
    build(&dir.join("src"), &dir.join("out")).unwrap();
    dir.join("out")
}

/// Construit un site invalide et retourne le message d'erreur.
fn failure(files: &[(&str, &str)]) -> String {
    let dir = fixture("site", files);
    let error = build(&dir.join("src"), &dir.join("out")).unwrap_err();
    error
        .to_string()
        .replace(dir.join("src").to_str().unwrap(), "src")
}

#[test]
fn markdown_page_is_wrapped_in_the_default_layout() {
    let out = built(&[
        ("src/layouts/default.html", LAYOUT),
        ("src/partials/nav.html", NAV),
        (
            "src/pages/index.md",
            "# Bienvenue & co\n\nTexte **fort**.\n",
        ),
    ]);
    assert_eq!(
        read(&out.join("index.html")),
        "<!doctype html>\n<title>Bienvenue &amp; co</title>\n<link rel=\"stylesheet\" href=\"site.css\">\n\
         <nav><a href=\"index.html\">Accueil</a></nav>\n<main>\n\
         <h1 id=\"bienvenue-co\">Bienvenue &amp; co</h1>\n<p>Texte <strong>fort</strong>.</p>\n</main>\n"
    );
}

#[test]
fn nested_pages_get_a_relative_root() {
    let out = built(&[
        ("src/layouts/default.html", LAYOUT),
        ("src/partials/nav.html", NAV),
        ("src/pages/guide/deep/start.md", "# Départ\n"),
    ]);
    let html = read(&out.join("guide/deep/start.html"));
    assert!(html.contains("href=\"../../site.css\""), "{html}");
    assert!(html.contains("<a href=\"../../index.html\">"), "{html}");
}

#[test]
fn front_matter_sets_title_layout_and_custom_variables() {
    let out = built(&[
        (
            "src/layouts/default.html",
            "<title>{{ title }}</title>{{ content }}",
        ),
        (
            "src/layouts/wide.html",
            "<body class=\"wide\" data-desc=\"{{ description }}\">{{ title }}|{{ content }}</body>",
        ),
        (
            "src/pages/a.md",
            "---\ntitle: Titre \"choisi\"\nlayout: wide\ndescription: \"Une <page>\"\n---\n# Autre\n",
        ),
    ]);
    assert_eq!(
        read(&out.join("a.html")),
        "<body class=\"wide\" data-desc=\"Une &lt;page&gt;\">Titre &quot;choisi&quot;|<h1 id=\"autre\">Autre</h1>\n</body>"
    );
}

#[test]
fn title_falls_back_to_the_file_name() {
    let out = built(&[
        ("src/layouts/default.html", "{{ title }}|{{ content }}"),
        ("src/pages/mentions-legales.md", "Pas de titre.\n"),
    ]);
    assert_eq!(
        read(&out.join("mentions-legales.html")),
        "mentions-legales|<p>Pas de titre.</p>\n"
    );
}

#[test]
fn html_pages_use_layouts_partials_and_variables() {
    let out = built(&[
        (
            "src/layouts/default.html",
            "<title>{{ title }}</title>{{ content }}",
        ),
        (
            "src/partials/card.html",
            "<div class=\"la-card\">{{ title }}</div>",
        ),
        (
            "src/pages/contact.html",
            "---\ntitle: Contact\n---\n<h1>{{ title }}</h1>\n{{> card }}\n",
        ),
    ]);
    assert_eq!(
        read(&out.join("contact.html")),
        "<title>Contact</title><h1>Contact</h1>\n<div class=\"la-card\">Contact</div>\n"
    );
}

#[test]
fn layout_none_writes_the_page_alone() {
    let out = built(&[(
        "src/pages/brut.html",
        "---\nlayout: none\n---\n<!doctype html>\n<p>{{ url }}</p>\n",
    )]);
    assert_eq!(
        read(&out.join("brut.html")),
        "<!doctype html>\n<p>brut.html</p>\n"
    );
}

#[test]
fn markdown_body_is_not_a_template_and_braces_can_be_escaped() {
    let out = built(&[
        ("src/layouts/default.html", "\\{{ littéral }}{{ content }}"),
        ("src/pages/a.md", "Écrivez `{{ title }}` dans le gabarit.\n"),
    ]);
    assert_eq!(
        read(&out.join("a.html")),
        "{{ littéral }}<p>Écrivez <code>{{ title }}</code> dans le gabarit.</p>\n"
    );
}

#[test]
fn links_to_markdown_pages_point_to_the_generated_html() {
    let out = built(&[
        ("src/layouts/default.html", "{{ content }}"),
        (
            "src/pages/a.md",
            "[b](b.md) [c](sub/c.md#x) [ext](https://example.org/x.md) [d](d.pdf)\n",
        ),
    ]);
    assert_eq!(
        read(&out.join("a.html")),
        "<p><a href=\"b.html\">b</a> <a href=\"sub/c.html#x\">c</a> \
         <a href=\"https://example.org/x.md\">ext</a> <a href=\"d.pdf\">d</a></p>\n"
    );
}

#[test]
fn other_files_are_copied_and_hidden_files_ignored() {
    let out = built(&[
        ("src/layouts/default.html", "{{ content }}"),
        ("src/pages/index.md", "# A\n"),
        ("src/pages/css/site.css", ".a{}"),
        ("src/pages/.secret", "x"),
        ("src/pages/.git/config", "x"),
    ]);
    assert_eq!(read(&out.join("css/site.css")), ".a{}");
    assert!(!out.join(".secret").exists());
    assert!(!out.join(".git").exists());
}

#[test]
fn report_counts_pages_and_copied_files() {
    let dir = fixture(
        "site",
        &[
            ("src/layouts/default.html", "{{ content }}"),
            ("src/pages/a.md", "a"),
            ("src/pages/b.html", "b"),
            ("src/pages/c.txt", "c"),
        ],
    );
    let report = build(&dir.join("src"), &dir.join("out")).unwrap();
    assert_eq!((report.pages, report.copied), (2, 1));
}

#[test]
fn unknown_variable_is_an_error_with_its_position() {
    assert_eq!(
        failure(&[
            ("src/layouts/default.html", "<html>\n<p>{{ auteur }}</p>\n"),
            ("src/pages/a.md", "a"),
        ]),
        "src/layouts/default.html:2: unknown variable `auteur` (page src/pages/a.md)"
    );
}

#[test]
fn missing_layout_and_partial_are_errors() {
    assert_eq!(
        failure(&[("src/pages/a.md", "a")]),
        "src/pages/a.md: layout `default` not found in src/layouts (use `layout: none` for a page without layout)"
    );
    assert_eq!(
        failure(&[
            ("src/layouts/default.html", "{{> pied }}"),
            ("src/pages/a.md", "a"),
        ]),
        "src/layouts/default.html:1: partial `pied` not found in src/partials (page src/pages/a.md)"
    );
}

#[test]
fn partial_cycles_are_detected() {
    assert_eq!(
        failure(&[
            ("src/layouts/default.html", "{{> a }}"),
            ("src/partials/a.html", "x\n{{> b }}"),
            ("src/partials/b.html", "{{> a }}"),
            ("src/pages/p.md", "p"),
        ]),
        "src/partials/b.html:1: partial `a` includes itself (page src/pages/p.md)"
    );
}

#[test]
fn malformed_templates_and_front_matter_are_errors() {
    assert_eq!(
        failure(&[
            ("src/layouts/default.html", "a\nb {{ title\n"),
            ("src/pages/a.md", "a"),
        ]),
        "src/layouts/default.html:2: unclosed `{{` (page src/pages/a.md)"
    );
    assert_eq!(
        failure(&[("src/pages/a.md", "---\ntitle: A\n# jamais fermé\n")]),
        "src/pages/a.md:1: front matter is not closed by `---`"
    );
    assert_eq!(
        failure(&[("src/pages/a.md", "---\ntitle: A\npas une clé\n---\n")]),
        "src/pages/a.md:3: expected `key: value`"
    );
}

#[test]
fn two_sources_for_the_same_page_are_an_error() {
    assert_eq!(
        failure(&[
            ("src/layouts/default.html", "{{ content }}"),
            ("src/pages/a.md", "a"),
            ("src/pages/a.html", "a"),
        ]),
        "src/pages/a.md: a.html is also produced by src/pages/a.html"
    );
}

#[test]
fn output_inside_the_source_is_refused() {
    let dir = fixture("site", &[("src/pages/a.md", "a")]);
    let error = build(&dir.join("src"), &dir.join("src/pages/out")).unwrap_err();
    assert!(
        error
            .to_string()
            .ends_with("output directory must not be inside the source directory"),
        "{error}"
    );
    let error = build(&dir.join("src"), &dir).unwrap_err();
    assert!(
        error
            .to_string()
            .ends_with("output directory must not contain the source directory"),
        "{error}"
    );
}

#[test]
fn missing_pages_directory_is_an_error() {
    let dir = fixture("site", &[("src/layouts/default.html", "")]);
    let error = build(&dir.join("src"), &dir.join("out")).unwrap_err();
    assert!(error.to_string().contains("pages"), "{error}");
}

#[test]
fn cli_builds_a_site_and_reports_it() {
    let dir = fixture(
        "site",
        &[
            ("src/layouts/default.html", "{{ content }}"),
            ("src/pages/index.md", "# A\n"),
            ("src/pages/logo.svg", "<svg/>"),
        ],
    );
    let out = dir.join("out");
    let (code, stdout, stderr) = run_cli(&[
        "site",
        dir.join("src").to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
    ]);
    assert_eq!((code, stderr.as_str()), (0, ""));
    assert!(stdout.contains("1 page, 1 file copied"), "{stdout}");
    assert!(out.join("index.html").is_file());
}

#[test]
fn cli_reports_errors_and_usage() {
    let dir = fixture("site", &[("src/pages/a.md", "a")]);
    let src = dir.join("src");
    let (code, _, stderr) = run_cli(&[
        "site",
        src.to_str().unwrap(),
        "-o",
        dir.join("out").to_str().unwrap(),
    ]);
    assert_eq!(code, 1);
    assert!(stderr.starts_with("error: "), "{stderr}");
    let (code, _, _) = run_cli(&["site", src.to_str().unwrap()]);
    assert_eq!(code, 2);
}

/// La documentation du dépôt se construit, et chaque lien de son menu mène à
/// une page produite.
#[test]
fn real_documentation_builds() {
    let docs = repo_root().join("docs");
    let out = fixture("site-docs", &[]).join("out");
    let report = build(&docs, &out).unwrap();
    assert!(report.pages >= 11, "{} pages seulement", report.pages);

    let nav = read(&docs.join("partials/nav.html"));
    let links: Vec<&str> = nav
        .split("href=\"{{ root }}")
        .skip(1)
        .map(|rest| rest.split('"').next().unwrap())
        .collect();
    assert!(links.len() >= 11, "{links:?}");
    for link in links {
        assert!(out.join(link).is_file(), "lien du menu sans page : {link}");
    }
    let page = read(&out.join("components/buttons.html"));
    assert!(
        page.contains("href=\"../../dist/aurora.min.css\""),
        "{page}"
    );
    assert!(page.contains("<title>Boutons"), "titre absent");
}

#[test]
fn site_configuration_provides_variables_that_pages_can_override() {
    let out = built(&[
        (
            "src/site.conf",
            "# Identité du site\nname: Mon \"site\"\nlang: fr\n\nowner: \"ACME <SAS>\"\n",
        ),
        (
            "src/layouts/default.html",
            "{{ name }}|{{ lang }}|{{ owner }}|{{ content }}",
        ),
        ("src/pages/a.md", "a\n"),
        ("src/pages/b.md", "---\nlang: en\n---\nb\n"),
    ]);
    assert_eq!(
        read(&out.join("a.html")),
        "Mon &quot;site&quot;|fr|ACME &lt;SAS&gt;|<p>a</p>\n"
    );
    assert_eq!(
        read(&out.join("b.html")),
        "Mon &quot;site&quot;|en|ACME &lt;SAS&gt;|<p>b</p>\n"
    );
}

#[test]
fn malformed_site_configuration_is_an_error() {
    assert_eq!(
        failure(&[
            ("src/site.conf", "name: A\nsans deux-points\n"),
            ("src/pages/a.md", "a")
        ]),
        "src/site.conf:2: expected `key: value`"
    );
}

#[test]
fn markdown_body_becomes_a_template_on_request() {
    let out = built(&[
        ("src/site.conf", "owner: ACME & Fils\n"),
        ("src/layouts/default.html", "{{ content }}"),
        (
            "src/pages/a.md",
            "---\ntemplate: true\n---\nÉdité par **{{ owner }}**, voir `\\{{ owner }}`.\n",
        ),
    ]);
    assert_eq!(
        read(&out.join("a.html")),
        "<p>Édité par <strong>ACME &amp; Fils</strong>, voir <code>{{ owner }}</code>.</p>\n"
    );
    assert_eq!(
        failure(&[
            ("src/layouts/default.html", "{{ content }}"),
            (
                "src/pages/a.md",
                "---\ntemplate: true\n---\n\nligne\n{{ inconnue }}\n"
            ),
        ]),
        "src/pages/a.md:6: unknown variable `inconnue`"
    );
}

#[test]
fn site_url_gives_canonical_addresses_and_a_sitemap() {
    let out = built(&[
        ("src/site.conf", "url: https://example.org/\n"),
        ("src/layouts/default.html", "{{ canonical }}"),
        ("src/pages/index.md", "a"),
        ("src/pages/guide/index.md", "b"),
        ("src/pages/guide/a&b.md", "c"),
        ("src/pages/404.html", "---\nsitemap: false\n---\nperdu"),
    ]);
    assert_eq!(read(&out.join("index.html")), "https://example.org/");
    assert_eq!(
        read(&out.join("guide/index.html")),
        "https://example.org/guide/"
    );
    assert_eq!(
        read(&out.join("guide/a&b.html")),
        "https://example.org/guide/a&amp;b.html"
    );
    assert_eq!(
        read(&out.join("sitemap.xml")),
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n\
         <url><loc>https://example.org/guide/a&amp;b.html</loc></url>\n\
         <url><loc>https://example.org/guide/</loc></url>\n\
         <url><loc>https://example.org/</loc></url>\n</urlset>\n"
    );
}

#[test]
fn no_site_url_means_no_sitemap_and_no_canonical() {
    let out = built(&[
        ("src/layouts/default.html", "{{ content }}"),
        ("src/pages/a.md", "a"),
    ]);
    assert!(!out.join("sitemap.xml").exists());
    assert_eq!(
        failure(&[
            ("src/layouts/default.html", "{{ canonical }}"),
            ("src/pages/a.md", "a")
        ]),
        "src/layouts/default.html:1: unknown variable `canonical` (page src/pages/a.md)"
    );
}

#[test]
fn a_hand_written_sitemap_is_kept() {
    let out = built(&[
        ("src/site.conf", "url: https://example.org\n"),
        ("src/layouts/default.html", "{{ content }}"),
        ("src/pages/a.md", "a"),
        ("src/pages/sitemap.xml", "<mine/>"),
    ]);
    assert_eq!(read(&out.join("sitemap.xml")), "<mine/>");
}

#[test]
fn well_known_directory_is_copied() {
    let out = built(&[
        ("src/layouts/default.html", "{{ content }}"),
        ("src/pages/a.md", "a"),
        (
            "src/pages/.well-known/security.txt",
            "Contact: mailto:a@example.org\n",
        ),
        ("src/pages/.well-known/.cache", "x"),
    ]);
    assert_eq!(
        read(&out.join(".well-known/security.txt")),
        "Contact: mailto:a@example.org\n"
    );
    assert!(!out.join(".well-known/.cache").exists());
}

#[test]
fn json_filter_escapes_a_value_for_a_json_string_inside_a_script() {
    let out = built(&[
        ("src/site.conf", "name: A \"b\" </script> & c\\d é\n"),
        (
            "src/layouts/default.html",
            "<script type=\"application/ld+json\">{\"name\": \"{{ name | json }}\"}</script>{{name|json}}",
        ),
        ("src/pages/a.md", "a"),
    ]);
    let expected = "A \\\"b\\\" \\u003c/script\\u003e \\u0026 c\\\\d é";
    assert_eq!(
        read(&out.join("a.html")),
        format!(
            "<script type=\"application/ld+json\">{{\"name\": \"{expected}\"}}</script>{expected}"
        )
    );
}

#[test]
fn unknown_filter_and_unknown_filtered_variable_are_errors() {
    assert_eq!(
        failure(&[
            ("src/site.conf", "name: A\n"),
            ("src/layouts/default.html", "{{ name | upper }}"),
            ("src/pages/a.md", "a"),
        ]),
        "src/layouts/default.html:1: unknown filter `upper` (page src/pages/a.md)"
    );
    assert_eq!(
        failure(&[
            ("src/layouts/default.html", "{{ absent | json }}"),
            ("src/pages/a.md", "a"),
        ]),
        "src/layouts/default.html:1: unknown variable `absent` (page src/pages/a.md)"
    );
}

#[test]
fn site_url_variable_is_the_site_address_with_a_trailing_slash() {
    for configured in ["https://example.org", "https://example.org/"] {
        let out = built(&[
            ("src/site.conf", &format!("url: {configured}\n")),
            ("src/layouts/default.html", "{{ site_url }}|{{ url }}"),
            ("src/pages/guide/a.md", "a"),
        ]);
        assert_eq!(
            read(&out.join("guide/a.html")),
            "https://example.org/|guide/a.html"
        );
    }
    assert_eq!(
        failure(&[
            ("src/layouts/default.html", "{{ site_url }}"),
            ("src/pages/a.md", "a"),
        ]),
        "src/layouts/default.html:1: unknown variable `site_url` (page src/pages/a.md)"
    );
}
