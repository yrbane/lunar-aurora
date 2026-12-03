//! Conversion Markdown → HTML : le sous-ensemble dont la documentation a besoin.

mod common;

use aurora::markdown::to_html;
use common::repo_root;

#[test]
fn paragraphs_are_separated_by_blank_lines() {
    assert_eq!(
        to_html("Bonjour\nle monde\n\nSuite"),
        "<p>Bonjour\nle monde</p>\n<p>Suite</p>\n"
    );
}

#[test]
fn empty_source_gives_empty_output() {
    assert_eq!(to_html(""), "");
    assert_eq!(to_html("\n\n  \n"), "");
}

#[test]
fn headings_get_a_level_and_an_anchor() {
    assert_eq!(to_html("# Titre"), "<h1 id=\"titre\">Titre</h1>\n");
    assert_eq!(
        to_html("### Mode clair / sombre : été"),
        "<h3 id=\"mode-clair-sombre-été\">Mode clair / sombre : été</h3>\n"
    );
    // Sept dièses ne font pas un titre, et il faut une espace après les dièses.
    assert_eq!(to_html("####### Trop"), "<p>####### Trop</p>\n");
    assert_eq!(to_html("#Collé"), "<p>#Collé</p>\n");
}

#[test]
fn duplicate_heading_anchors_are_numbered() {
    assert_eq!(
        to_html("## Usage\n\n## Usage\n\n## Usage"),
        "<h2 id=\"usage\">Usage</h2>\n<h2 id=\"usage-2\">Usage</h2>\n<h2 id=\"usage-3\">Usage</h2>\n"
    );
}

#[test]
fn heading_anchor_ignores_inline_markup() {
    assert_eq!(
        to_html("## La classe `la-btn`"),
        "<h2 id=\"la-classe-la-btn\">La classe <code>la-btn</code></h2>\n"
    );
}

#[test]
fn heading_anchor_ignores_entities() {
    assert_eq!(
        to_html("## Clair & sombre&nbsp;: A < B"),
        "<h2 id=\"clair-sombre-a-b\">Clair &amp; sombre&nbsp;: A &lt; B</h2>\n"
    );
}

#[test]
fn text_is_escaped() {
    assert_eq!(
        to_html("a < b & c > d \"e\""),
        "<p>a &lt; b &amp; c &gt; d \"e\"</p>\n"
    );
}

#[test]
fn entities_and_inline_tags_pass_through() {
    assert_eq!(
        to_html("Appuyez sur <kbd>Échap</kbd>&nbsp;: &#8594; fin"),
        "<p>Appuyez sur <kbd>Échap</kbd>&nbsp;: &#8594; fin</p>\n"
    );
}

#[test]
fn emphasis_and_strong() {
    assert_eq!(
        to_html("**gras** et *italique* et _aussi_"),
        "<p><strong>gras</strong> et <em>italique</em> et <em>aussi</em></p>\n"
    );
    assert_eq!(
        to_html("**gras avec *italique* dedans**"),
        "<p><strong>gras avec <em>italique</em> dedans</strong></p>\n"
    );
}

#[test]
fn lone_markers_and_snake_case_stay_literal() {
    assert_eq!(to_html("2 * 3 * 4"), "<p>2 * 3 * 4</p>\n");
    assert_eq!(
        to_html("la variable snake_case_name"),
        "<p>la variable snake_case_name</p>\n"
    );
    assert_eq!(to_html("une *étoile seule"), "<p>une *étoile seule</p>\n");
    assert_eq!(
        to_html("\\*pas en italique\\*"),
        "<p>*pas en italique*</p>\n"
    );
}

#[test]
fn inline_code_is_literal() {
    assert_eq!(
        to_html("Utilisez `<dialog>` et `a * b * c`."),
        "<p>Utilisez <code>&lt;dialog&gt;</code> et <code>a * b * c</code>.</p>\n"
    );
    // Double accent grave : le code peut contenir un accent grave.
    assert_eq!(to_html("``a ` b``"), "<p><code>a ` b</code></p>\n");
    assert_eq!(to_html("un ` seul"), "<p>un ` seul</p>\n");
}

#[test]
fn links_and_images() {
    assert_eq!(
        to_html("Voir [les **surcouches**](overlays.md#x \"Titre\")."),
        "<p>Voir <a href=\"overlays.md#x\" title=\"Titre\">les <strong>surcouches</strong></a>.</p>\n"
    );
    assert_eq!(
        to_html("![Un chat](img/chat.png)"),
        "<p><img src=\"img/chat.png\" alt=\"Un chat\"></p>\n"
    );
    assert_eq!(
        to_html("[a](x?b=1&c=\"2\")"),
        "<p><a href=\"x?b=1&amp;c=&quot;2&quot;\">a</a></p>\n"
    );
    assert_eq!(to_html("[pas un lien] (x)"), "<p>[pas un lien] (x)</p>\n");
}

#[test]
fn fenced_code_is_escaped_and_tagged_with_its_language() {
    assert_eq!(
        to_html("```html\n<div class=\"a\">\n  **x** & y\n</div>\n```"),
        "<pre><code class=\"language-html\">&lt;div class=\"a\"&gt;\n  **x** &amp; y\n&lt;/div&gt;\n</code></pre>\n"
    );
    assert_eq!(
        to_html("```\na\n\nb\n```"),
        "<pre><code>a\n\nb\n</code></pre>\n"
    );
}

#[test]
fn unclosed_fence_runs_to_the_end() {
    assert_eq!(
        to_html("```js\nlet a;\n# pas un titre"),
        "<pre><code class=\"language-js\">let a;\n# pas un titre\n</code></pre>\n"
    );
}

#[test]
fn longer_fence_can_contain_a_shorter_one() {
    assert_eq!(
        to_html("````md\n```js\nx\n```\n````"),
        "<pre><code class=\"language-md\">```js\nx\n```\n</code></pre>\n"
    );
}

#[test]
fn unordered_and_ordered_lists() {
    assert_eq!(
        to_html("- un\n- **deux**\n* trois"),
        "<ul>\n<li>un</li>\n<li><strong>deux</strong></li>\n<li>trois</li>\n</ul>\n"
    );
    assert_eq!(
        to_html("1. un\n2. deux"),
        "<ol>\n<li>un</li>\n<li>deux</li>\n</ol>\n"
    );
    assert_eq!(
        to_html("3. trois\n4. quatre"),
        "<ol start=\"3\">\n<li>trois</li>\n<li>quatre</li>\n</ol>\n"
    );
}

#[test]
fn list_items_continue_on_indented_lines() {
    assert_eq!(
        to_html("- première ligne\n  suite\n- autre"),
        "<ul>\n<li>première ligne\nsuite</li>\n<li>autre</li>\n</ul>\n"
    );
}

#[test]
fn nested_lists() {
    assert_eq!(
        to_html("- a\n  - a1\n  - a2\n- b\n  1. b1"),
        "<ul>\n<li>a\n<ul>\n<li>a1</li>\n<li>a2</li>\n</ul>\n</li>\n<li>b\n<ol>\n<li>b1</li>\n</ol>\n</li>\n</ul>\n"
    );
}

#[test]
fn a_list_ends_at_the_first_unindented_paragraph() {
    assert_eq!(
        to_html("- a\n\nTexte"),
        "<ul>\n<li>a</li>\n</ul>\n<p>Texte</p>\n"
    );
}

#[test]
fn blockquotes_contain_blocks() {
    assert_eq!(
        to_html("> **Note** : attention\n> suite\n>\n> - un"),
        "<blockquote>\n<p><strong>Note</strong> : attention\nsuite</p>\n<ul>\n<li>un</li>\n</ul>\n</blockquote>\n"
    );
}

#[test]
fn horizontal_rule() {
    assert_eq!(to_html("a\n\n---\n\nb"), "<p>a</p>\n<hr>\n<p>b</p>\n");
    assert_eq!(to_html("***"), "<hr>\n");
}

#[test]
fn tables() {
    assert_eq!(
        to_html("| Classe | Rôle |\n|---|:--:|\n| `la-btn` | Bouton |\n| a \\| b | c |"),
        "<table>\n<thead>\n<tr><th>Classe</th><th>Rôle</th></tr>\n</thead>\n<tbody>\n\
         <tr><td><code>la-btn</code></td><td>Bouton</td></tr>\n<tr><td>a | b</td><td>c</td></tr>\n</tbody>\n</table>\n"
    );
    // Sans ligne de séparation, ce n'est pas un tableau.
    assert_eq!(to_html("| a | b |"), "<p>| a | b |</p>\n");
}

#[test]
fn html_blocks_pass_through_untouched() {
    let block = "<div class=\"la-card\">\n    <p>**pas** du *Markdown* & co</p>\n</div>";
    assert_eq!(to_html(block), format!("{block}\n"));
    assert_eq!(
        to_html("Avant\n\n<!-- commentaire -->\n\nAprès"),
        "<p>Avant</p>\n<!-- commentaire -->\n<p>Après</p>\n"
    );
}

#[test]
fn blocks_can_follow_each_other_without_blank_lines() {
    assert_eq!(
        to_html("Texte\n## Titre\n- un\n```\nx\n```\nFin"),
        "<p>Texte</p>\n<h2 id=\"titre\">Titre</h2>\n<ul>\n<li>un</li>\n</ul>\n<pre><code>x\n</code></pre>\n<p>Fin</p>\n"
    );
}

#[test]
fn windows_line_endings_are_accepted() {
    assert_eq!(
        to_html("# A\r\n\r\ntexte\r\n"),
        "<h1 id=\"a\">A</h1>\n<p>texte</p>\n"
    );
}

/// Chaque fichier de la documentation se convertit, et ses blocs de code
/// ressortent tous : aucun n'est avalé par un autre bloc.
#[test]
fn real_documentation_converts() {
    let docs = repo_root().join("docs/pages/components");
    let mut checked = 0;
    for entry in std::fs::read_dir(docs).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "md") {
            continue;
        }
        let source = std::fs::read_to_string(&path).unwrap();
        let fences = source
            .lines()
            .filter(|line| line.starts_with("```"))
            .count();
        let html = to_html(&source);
        assert_eq!(
            html.matches("<pre><code").count(),
            fences / 2,
            "{}",
            path.display()
        );
        assert!(html.starts_with("<h1 id="), "{}", path.display());
        checked += 1;
    }
    assert!(checked >= 9, "{checked} fichiers seulement");
}

#[test]
fn autolinks() {
    assert_eq!(
        to_html("Voir <https://example.org/a?b=1&c=2>."),
        "<p>Voir <a href=\"https://example.org/a?b=1&amp;c=2\">https://example.org/a?b=1&amp;c=2</a>.</p>\n"
    );
}

/// Un document coupé n'importe où (clôture, lien ou emphase non fermés) se
/// convertit quand même, sans panique.
#[test]
fn truncated_documents_never_panic() {
    let root = repo_root();
    let mut sources = vec![
        std::fs::read_to_string(root.join("README.md")).unwrap(),
        std::fs::read_to_string(root.join("CHANGELOG.md")).unwrap(),
    ];
    for entry in std::fs::read_dir(root.join("docs/pages/components")).unwrap() {
        sources.push(std::fs::read_to_string(entry.unwrap().path()).unwrap());
    }
    for source in &sources {
        for (cut, _) in source.char_indices().step_by(7) {
            to_html(&source[..cut]);
            to_html(&source[cut..]);
        }
    }
}
