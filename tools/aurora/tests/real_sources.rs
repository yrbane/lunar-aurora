//! Propriétés vérifiées sur les vraies sources du framework.

mod common;

use aurora::css::{TokenKind, bundle, minify, tokenize};
use common::repo_root;
use std::path::{Path, PathBuf};

/// Taille de `dist/aurora.min.css` avant le passage à l'outil Rust.
const SIZE_BUDGET: usize = 231_186;

/// Jetons significatifs : sans espaces, sans commentaires, sans le
/// point-virgule qui précède une accolade fermante.
fn significant(css: &str) -> Vec<(TokenKind, String)> {
    let tokens: Vec<_> = tokenize(css)
        .into_iter()
        .filter(|t| !matches!(t.kind, TokenKind::Whitespace | TokenKind::Comment))
        .collect();
    tokens
        .iter()
        .enumerate()
        .filter(|(i, t)| {
            let before_brace = tokens
                .get(i + 1)
                .is_some_and(|next| next.kind == TokenKind::RightBrace);
            !(t.kind == TokenKind::Semicolon && before_brace)
        })
        .map(|(_, t)| (t.kind, t.text.to_string()))
        .collect()
}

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

fn sources() -> Vec<(PathBuf, String)> {
    let mut files = Vec::new();
    css_files(&repo_root().join("src"), &mut files);
    assert!(files.len() >= 20, "sources introuvables");
    files
        .into_iter()
        .map(|path| {
            let css = std::fs::read_to_string(&path).unwrap();
            (path, css)
        })
        .collect()
}

#[test]
fn minify_preserves_tokens_of_every_source_file() {
    for (path, css) in sources() {
        // Les valeurs de propriétés personnalisées sont recopiées telles
        // quelles : la comparaison porte donc sur tous les jetons.
        let (before, after) = (significant(&css), significant(&minify(&css)));
        let first_gap = before.iter().zip(&after).position(|(a, b)| a != b);
        assert_eq!(
            first_gap.map(|i| (&before[i], &after[i])),
            None,
            "{}",
            path.display()
        );
        assert_eq!(before.len(), after.len(), "{}", path.display());
    }
}

#[test]
fn minify_is_idempotent_on_every_source_file() {
    for (path, css) in sources() {
        let once = minify(&css);
        assert!(minify(&once) == once, "{}", path.display());
    }
}

#[test]
fn all_three_entries_bundle_without_error() {
    for entry in ["aurora.css", "aurora-admin.css", "aurora-blog.css"] {
        let result = bundle(&repo_root().join("src").join(entry));
        assert!(result.is_ok(), "{entry}: {:?}", result.err());
    }
}

#[test]
fn bundle_has_no_import_left_and_no_warning() {
    let bundled = bundle(&repo_root().join("src/aurora.css")).unwrap();
    let imports = tokenize(&bundled.css)
        .iter()
        .filter(|t| t.kind == TokenKind::AtKeyword && t.text.eq_ignore_ascii_case("@import"))
        .count();
    assert_eq!(imports, 0);
    assert_eq!(bundled.warnings, Vec::<String>::new());
}

#[test]
fn committed_dist_is_up_to_date_and_within_budget() {
    let root = repo_root();
    let expected = minify(&bundle(&root.join("src/aurora.css")).unwrap().css);
    let committed = std::fs::read_to_string(root.join("dist/aurora.min.css")).unwrap();
    assert!(
        committed == expected,
        "dist/aurora.min.css n'est pas à jour : relancer `aurora css src/aurora.css -o dist/aurora.min.css`"
    );
    assert!(committed.len() <= SIZE_BUDGET, "{} octets", committed.len());
}
