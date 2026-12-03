//! Aucune requête tierce : feuilles de style et pages d'exemple ne chargent
//! que des fichiers présents dans le dépôt.

mod common;

use aurora::css::{TokenKind, bundle, tokenize};
use common::repo_root;
use std::path::{Path, PathBuf};

fn css_files(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            css_files(&path, found);
        } else if path.extension().is_some_and(|e| e == "css") {
            found.push(path);
        }
    }
}

/// Les sources et le bundle livré.
fn stylesheets() -> Vec<PathBuf> {
    let root = repo_root();
    let mut files = vec![root.join("dist/aurora.min.css")];
    css_files(&root.join("src"), &mut files);
    files
}

/// Cibles de toutes les `url()` d'une feuille, quotées ou non.
fn url_targets(css: &str) -> Vec<String> {
    let tokens: Vec<_> = tokenize(css)
        .into_iter()
        .filter(|t| !matches!(t.kind, TokenKind::Whitespace | TokenKind::Comment))
        .collect();
    let mut targets = Vec::new();
    for (i, token) in tokens.iter().enumerate() {
        match token.kind {
            TokenKind::Url => {
                let inner = &token.text[token.text.find('(').unwrap() + 1..];
                targets.push(inner.trim_end_matches(')').trim().to_string());
            }
            TokenKind::Function if token.text.eq_ignore_ascii_case("url(") => {
                if let Some(next) = tokens.get(i + 1).filter(|t| t.kind == TokenKind::String) {
                    targets.push(next.text[1..next.text.len() - 1].to_string());
                }
            }
            _ => {}
        }
    }
    targets
}

fn is_remote(target: &str) -> bool {
    let lower = target.to_ascii_lowercase();
    lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("//")
}

#[test]
fn stylesheets_reference_no_remote_resource() {
    let mut remote = Vec::new();
    for path in stylesheets() {
        let css = std::fs::read_to_string(&path).unwrap();
        for target in url_targets(&css).into_iter().filter(|t| is_remote(t)) {
            remote.push(format!("{}: {target}", path.display()));
        }
    }
    assert_eq!(remote, Vec::<String>::new());
}

#[test]
fn every_font_url_points_to_a_committed_file() {
    let mut checked = 0;
    for path in stylesheets() {
        let css = std::fs::read_to_string(&path).unwrap();
        for target in url_targets(&css) {
            if !target.ends_with(".woff2") {
                continue;
            }
            let file = path.parent().unwrap().join(&target);
            assert!(file.is_file(), "{}: {target}", path.display());
            checked += 1;
        }
    }
    assert!(checked >= 10, "{checked} polices référencées seulement");
}

#[test]
fn bundle_embeds_text_and_icon_fonts_but_not_emojis() {
    let css = bundle(&repo_root().join("src/aurora.css")).unwrap().css;
    assert!(css.contains("font-family: 'Recursive'"));
    assert!(css.contains("font-family: 'Material Symbols Outlined'"));
    assert!(css.contains("../fonts/recursive-latin.woff2"));
    // Les émojis sont un module à charger explicitement.
    assert!(!css.contains("noto-color-emoji"));
}

#[test]
fn every_font_family_has_its_license() {
    let licenses = repo_root().join("fonts/licenses");
    for name in [
        "OFL-Recursive.txt",
        "OFL-NotoColorEmoji.txt",
        "Apache-2.0-MaterialSymbols.txt",
    ] {
        let text = std::fs::read_to_string(licenses.join(name)).unwrap();
        assert!(text.len() > 1000, "{name}");
    }
}

/// Balises qui déclenchent un chargement à l'ouverture de la page.
const LOADING_TAGS: [&str; 7] = [
    "<link", "<script", "<img", "<iframe", "<source", "<video", "<audio",
];

#[test]
fn example_pages_load_nothing_from_a_third_party() {
    let mut remote = Vec::new();
    for entry in std::fs::read_dir(repo_root().join("examples")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "html") {
            continue;
        }
        let html = std::fs::read_to_string(&path).unwrap();
        for tag in LOADING_TAGS {
            for (start, _) in html.match_indices(tag) {
                let end = html[start..].find('>').map_or(html.len(), |i| start + i);
                let element = html[start..end].to_ascii_lowercase();
                // `rel="canonical"` et consorts ne chargent rien.
                let loads = !element.starts_with("<link")
                    || [
                        "stylesheet",
                        "preconnect",
                        "preload",
                        "icon",
                        "modulepreload",
                    ]
                    .iter()
                    .any(|rel| element.contains(rel));
                let is_remote = ["=\"http", "='http", "=\"//", "='//"]
                    .iter()
                    .any(|needle| element.contains(needle));
                if loads && is_remote {
                    let line = html[..start].lines().count() + 1;
                    remote.push(format!("{}:{line}", path.display()));
                }
            }
        }
    }
    assert_eq!(remote, Vec::<String>::new());
}
