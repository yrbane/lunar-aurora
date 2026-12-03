//! Découpage modulaire : un fichier par thème et par composant, chacun
//! référencé par son index et utilisable dans une entrée à la carte.

mod common;

use aurora::css::{TokenKind, bundle, minify, tokenize};
use common::repo_root;
use std::path::Path;

/// Noms des fichiers CSS d'un dossier de modules, triés.
fn modules(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| name.ends_with(".css"))
        .collect();
    names.sort();
    names
}

/// Jetons significatifs d'un index, hors `@import url('…');`.
fn leftover_after_imports(index: &str, folder: &str) -> (Vec<String>, Vec<String>) {
    let css = std::fs::read_to_string(repo_root().join("src").join(index)).unwrap();
    let tokens: Vec<_> = tokenize(&css)
        .into_iter()
        .filter(|t| !matches!(t.kind, TokenKind::Whitespace | TokenKind::Comment))
        .collect();
    let prefix = format!("./{folder}/");
    let (mut imported, mut leftover) = (Vec::new(), Vec::new());
    for chunk in tokens.chunks(5) {
        let texts: Vec<&str> = chunk.iter().map(|t| t.text).collect();
        match texts.as_slice() {
            ["@import", "url(", target, ")", ";"] if target[1..].starts_with(&prefix) => {
                imported.push(target[1 + prefix.len()..target.len() - 1].to_string());
            }
            other => leftover.push(other.join(" ")),
        }
    }
    imported.sort();
    (imported, leftover)
}

#[test]
fn each_index_imports_every_module_of_its_folder_and_nothing_else() {
    for (index, folder) in [("themes.css", "themes"), ("components.css", "components")] {
        let (imported, leftover) = leftover_after_imports(index, folder);
        assert_eq!(leftover, Vec::<String>::new(), "{index}");
        assert_eq!(
            imported,
            modules(&repo_root().join("src").join(folder)),
            "{index}"
        );
    }
}

#[test]
fn every_module_bundles_on_its_own() {
    for folder in ["themes", "components"] {
        let dir = repo_root().join("src").join(folder);
        for name in modules(&dir) {
            let result = bundle(&dir.join(&name));
            assert!(result.is_ok(), "{folder}/{name}: {:?}", result.err());
        }
    }
}

#[test]
fn modules_are_fine_grained() {
    let src = repo_root().join("src");
    assert!(modules(&src.join("themes")).len() >= 19);
    assert!(modules(&src.join("components")).len() >= 23);
}

#[test]
fn an_a_la_carte_entry_is_much_smaller_than_the_full_bundle() {
    let root = repo_root();
    let work = root.join("target/a-la-carte");
    std::fs::create_dir_all(&work).unwrap();
    let entry = work.join("entry.css");
    std::fs::write(
        &entry,
        "@layer reset, tokens, themes, components;\n\
         @import url('../../src/tokens.css') layer(tokens);\n\
         @import url('../../src/themes/base.css') layer(themes);\n\
         @import url('../../src/reset.css') layer(reset);\n\
         @import url('../../src/components/button.css') layer(components);\n",
    )
    .unwrap();
    let css = minify(&bundle(&entry).unwrap().css);
    let full = std::fs::read_to_string(root.join("dist/aurora.min.css")).unwrap();
    assert!(css.contains(".la-btn"));
    assert!(!css.contains("[data-theme=\"mario\"]"));
    assert!(css.len() * 4 < full.len(), "{} octets", css.len());
}

/// Texte de la déclaration `name: …;` dans `css`, s'il y en a exactement une.
fn single_declaration<'a>(css: &'a str, name: &str) -> Option<&'a str> {
    let needle = format!("{name}:");
    let mut found = css.match_indices(&needle);
    let (start, _) = found.next()?;
    if found.next().is_some() {
        return None;
    }
    let end = css[start..].find(';')?;
    Some(&css[start..start + end])
}

#[test]
fn light_and_dark_values_are_written_once_with_light_dark() {
    let src = repo_root().join("src");
    let tokens = std::fs::read_to_string(src.join("tokens.css")).unwrap();
    let base = std::fs::read_to_string(src.join("themes/base.css")).unwrap();
    for name in [
        "--la-surface-0",
        "--la-text",
        "--la-border",
        "--la-primary",
        "--la-shadow-sm",
        "--la-gradient-hero",
    ] {
        let declaration = single_declaration(&tokens, name);
        assert!(
            declaration.is_some_and(|d| d.contains("light-dark(")),
            "{name}"
        );
        assert!(
            !base.contains(&format!("{name}:")),
            "{name} redéfini dans base.css"
        );
    }
    for name in ["--la-code-bg", "--la-syntax-keyword"] {
        let declaration = single_declaration(&base, name);
        assert!(
            declaration.is_some_and(|d| d.contains("light-dark(")),
            "{name}"
        );
    }
    // Le mode ne se choisit plus que par `color-scheme`.
    assert!(!base.contains("prefers-color-scheme"));
    assert!(base.contains("[data-theme=\"dark\"] {\n    color-scheme: dark;\n}"));
    assert!(base.contains("[data-theme=\"light\"] {\n    color-scheme: light;\n}"));
}
