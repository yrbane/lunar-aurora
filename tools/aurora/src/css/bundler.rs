//! Assemblage d'une feuille de style : chaque `@import` local est remplacé
//! par le contenu du fichier visé, enveloppé selon ses qualificatifs
//! (`layer`, `supports`, requête média).

use std::fmt;
use std::path::{Path, PathBuf};

use super::tokenizer::{Token, TokenKind, tokenize};

#[derive(Debug, PartialEq, Eq)]
pub enum CssErrorKind {
    NotFound,
    NotUtf8,
    Io(String),
    ImportCycle,
    ImportAfterRule,
    InvalidImport,
    /// Bloc non fermé, fermeture orpheline, ou chaîne, commentaire ou `url()` non terminé.
    Unbalanced,
    /// `@import` distant placé après du contenu local : le remonter en tête changerait l'ordre.
    RemoteImportAfterContent,
}

#[derive(Debug, PartialEq, Eq)]
pub struct CssError {
    pub path: PathBuf,
    pub line: u32,
    pub column: u32,
    pub kind: CssErrorKind,
}

impl fmt::Display for CssError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match &self.kind {
            CssErrorKind::NotFound => "file not found",
            CssErrorKind::NotUtf8 => "file is not valid UTF-8",
            CssErrorKind::Io(message) => message,
            CssErrorKind::ImportCycle => "import cycle",
            CssErrorKind::ImportAfterRule => "@import must come before any rule",
            CssErrorKind::InvalidImport => "invalid @import",
            CssErrorKind::Unbalanced => "unbalanced block or unterminated string, comment or url()",
            CssErrorKind::RemoteImportAfterContent => {
                "remote @import after local content cannot be hoisted without reordering"
            }
        };
        write!(
            f,
            "{}:{}:{}: {}",
            self.path.display(),
            self.line,
            self.column,
            message
        )
    }
}

impl std::error::Error for CssError {}

pub struct Bundle {
    pub css: String,
    pub warnings: Vec<String>,
    /// Chemins canoniques de tous les fichiers lus, entrée comprise.
    pub sources: Vec<PathBuf>,
}

/// Assemble la feuille `entry` et tous ses imports locaux.
pub fn bundle(entry: &Path) -> Result<Bundle, CssError> {
    let at_start = |kind| CssError {
        path: entry.to_path_buf(),
        line: 1,
        column: 1,
        kind,
    };
    let source = read_source(entry).map_err(at_start)?;
    let canonical = std::fs::canonicalize(entry).map_err(|e| at_start(io_kind(&e)))?;
    let mut bundler = Bundler {
        entry_dir: canonical.parent().map(Path::to_path_buf),
        stack: vec![canonical.clone()],
        warnings: Vec::new(),
        hoisted: Vec::new(),
        sources: vec![canonical.clone()],
        local_content: false,
    };
    let file = File {
        path: entry,
        canonical: &canonical,
    };
    let (body, head_len) = bundler.expand(&file, &source, &Qualifiers::default())?;
    let mut css = String::with_capacity(body.len());
    css.push_str(&body[..head_len]);
    for import in &bundler.hoisted {
        css.push('\n');
        css.push_str(import);
    }
    if !bundler.hoisted.is_empty() {
        css.push('\n');
    }
    css.push_str(&body[head_len..]);
    Ok(Bundle {
        css,
        warnings: bundler.warnings,
        sources: bundler.sources,
    })
}

fn io_kind(error: &std::io::Error) -> CssErrorKind {
    match error.kind() {
        std::io::ErrorKind::NotFound => CssErrorKind::NotFound,
        _ => CssErrorKind::Io(error.to_string()),
    }
}

/// Lit un fichier CSS en UTF-8, sans son éventuel BOM.
fn read_source(path: &Path) -> Result<String, CssErrorKind> {
    let bytes = std::fs::read(path).map_err(|e| io_kind(&e))?;
    let text = String::from_utf8(bytes).map_err(|_| CssErrorKind::NotUtf8)?;
    Ok(match text.strip_prefix('\u{feff}') {
        Some(stripped) => stripped.to_string(),
        None => text,
    })
}

fn is_trivia(kind: TokenKind) -> bool {
    matches!(kind, TokenKind::Whitespace | TokenKind::Comment)
}

fn is_remote(target: &str) -> bool {
    let lower = target.to_ascii_lowercase();
    lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("//")
}

/// Une `url()` est relative si elle n'a ni schéma, ni racine, ni simple fragment.
fn is_relative_url(url: &str) -> bool {
    let has_scheme = url.split_once(':').is_some_and(|(scheme, _)| {
        scheme.starts_with(|c: char| c.is_ascii_alphabetic())
            && scheme
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
    });
    !(url.is_empty() || has_scheme || url.starts_with('/') || url.starts_with('#'))
}

fn unquote(text: &str) -> &str {
    let quoted = text.len() >= 2
        && (text.starts_with('"') || text.starts_with('\''))
        && text.ends_with(&text[..1]);
    if quoted {
        &text[1..text.len() - 1]
    } else {
        text.trim_start_matches(['"', '\''])
    }
}

/// Cible d'un jeton `Url` : le texte entre `url(` et `)`.
fn url_token_target(text: &str) -> &str {
    let inner = &text[text.find('(').map_or(0, |i| i + 1)..];
    inner.strip_suffix(')').unwrap_or(inner).trim()
}

/// Indice du `;` qui termine l'instruction commençant en `from`, ou la fin de
/// l'entrée. `None` si une accolade apparaît avant : c'est alors un bloc.
fn statement_end(tokens: &[Token], from: usize) -> Option<usize> {
    use TokenKind::*;
    let mut depth = 0usize;
    for (i, token) in tokens.iter().enumerate().skip(from) {
        match token.kind {
            LeftParen | LeftSquare | Function => depth += 1,
            RightParen | RightSquare => depth = depth.saturating_sub(1),
            Semicolon if depth == 0 => return Some(i),
            LeftBrace | RightBrace => return None,
            _ => {}
        }
    }
    Some(tokens.len())
}

/// Premier jeton qui rend le fichier impossible à insérer tel quel dans un
/// autre : fermeture orpheline ou mal appariée, bloc resté ouvert, ou dernier
/// jeton (chaîne, commentaire, `url()`) non terminé.
fn first_imbalance<'t, 'a>(tokens: &'t [Token<'a>]) -> Option<&'t Token<'a>> {
    use TokenKind::*;
    let mut open: Vec<&Token> = Vec::new();
    for token in tokens {
        let expected: &[TokenKind] = match token.kind {
            LeftBrace | LeftParen | LeftSquare | Function => {
                open.push(token);
                continue;
            }
            RightBrace => &[LeftBrace],
            RightParen => &[LeftParen, Function],
            RightSquare => &[LeftSquare],
            _ => continue,
        };
        if !open.pop().is_some_and(|o| expected.contains(&o.kind)) {
            return Some(token);
        }
    }
    if let Some(unclosed) = open.last() {
        return Some(unclosed);
    }
    tokens.last().filter(|last| match last.kind {
        Comment => last.text.len() < 4 || !last.text.ends_with("*/"),
        TokenKind::String => !is_closed_string(last.text),
        Url => !last.text.ends_with(')'),
        _ => false,
    })
}

/// Une chaîne est fermée si elle se termine par son guillemet, non échappé.
fn is_closed_string(text: &str) -> bool {
    let Some(quote) = text.chars().next() else {
        return false;
    };
    let body = &text[quote.len_utf8()..];
    let Some(inner) = body.strip_suffix(quote) else {
        return false;
    };
    let trailing_backslashes = inner.chars().rev().take_while(|&c| c == '\\').count();
    trailing_backslashes % 2 == 0
}

/// Qualificatifs d'un `@import`. Une couche anonyme est notée `Some("")`.
#[derive(Debug, Default, Clone)]
struct Qualifiers {
    layer: Option<String>,
    /// Contenu des parenthèses de `supports(...)`.
    supports: Option<String>,
    media: Option<String>,
    /// Faux quand la combinaison ne peut plus s'écrire en un seul `@import`.
    unhoistable: bool,
}

impl Qualifiers {
    /// Qualificatifs effectifs d'un import `inner` situé dans un fichier
    /// lui-même importé avec `self`.
    fn combined_with(&self, inner: &Qualifiers) -> Qualifiers {
        fn merge(a: &Option<String>, b: &Option<String>, clash: &mut bool) -> Option<String> {
            if a.is_some() && b.is_some() {
                *clash = true;
            }
            a.clone().or_else(|| b.clone())
        }
        let mut unhoistable = self.unhoistable || inner.unhoistable;
        let layer = match (&self.layer, &inner.layer) {
            (Some(outer), Some(inner)) if !outer.is_empty() && !inner.is_empty() => {
                Some(format!("{outer}.{inner}"))
            }
            (outer, inner) => merge(outer, inner, &mut unhoistable),
        };
        Qualifiers {
            layer,
            supports: merge(&self.supports, &inner.supports, &mut unhoistable),
            media: merge(&self.media, &inner.media, &mut unhoistable),
            unhoistable,
        }
    }

    /// Écriture à la suite de la cible d'un `@import`.
    fn import_suffix(&self) -> String {
        let mut suffix = String::new();
        match self.layer.as_deref() {
            Some("") => suffix.push_str(" layer"),
            Some(name) => suffix.push_str(&format!(" layer({name})")),
            None => {}
        }
        if let Some(supports) = &self.supports {
            suffix.push_str(&format!(" supports({supports})"));
        }
        if let Some(media) = &self.media {
            suffix.push_str(&format!(" {media}"));
        }
        suffix
    }

    /// Enveloppe `body` dans les règles équivalentes, de l'extérieur vers
    /// l'intérieur : `@media`, `@supports`, `@layer`.
    fn wrap(&self, body: &str) -> String {
        let mut opening = String::new();
        let mut blocks = 0;
        if let Some(media) = &self.media {
            opening.push_str(&format!("@media {media} {{\n"));
            blocks += 1;
        }
        if let Some(supports) = &self.supports {
            opening.push_str(&format!("@supports {} {{\n", supports_condition(supports)));
            blocks += 1;
        }
        match self.layer.as_deref() {
            Some("") => opening.push_str("@layer {\n"),
            Some(name) => opening.push_str(&format!("@layer {name} {{\n")),
            None => {}
        }
        if self.layer.is_some() {
            blocks += 1;
        }
        format!("{opening}{body}{}", "\n}".repeat(blocks))
    }
}

/// `supports(display: grid)` contient une déclaration, à mettre entre
/// parenthèses ; `supports((a: b) and (c: d))` contient déjà une condition.
fn supports_condition(content: &str) -> String {
    let tokens = tokenize(content);
    let mut significant = tokens.iter().filter(|t| !is_trivia(t.kind));
    let is_declaration = matches!(
        (significant.next(), significant.next()),
        (Some(name), Some(colon))
            if name.kind == TokenKind::Ident && colon.kind == TokenKind::Colon
    );
    if is_declaration {
        format!("({content})")
    } else {
        content.to_string()
    }
}

struct Import {
    target: String,
    /// Cible telle qu'écrite dans la source, pour la réémettre à l'identique.
    raw_target: String,
    qualifiers: Qualifiers,
}

/// Analyse ce qui suit le mot-clé `@import`, point-virgule exclu.
fn parse_import(prelude: &[Token]) -> Option<Import> {
    use TokenKind::{Function, Ident, LeftParen, RightParen, Url};
    let skip_trivia = |mut i: usize| {
        while prelude.get(i).is_some_and(|t| is_trivia(t.kind)) {
            i += 1;
        }
        i
    };
    // Texte d'un groupe parenthésé ouvert par la fonction en `open` et indice suivant.
    let group = |open: usize| {
        let mut depth = 1usize;
        let mut content = String::new();
        for (i, token) in prelude.iter().enumerate().skip(open + 1) {
            match token.kind {
                LeftParen | Function => depth += 1,
                RightParen => depth -= 1,
                _ => {}
            }
            if depth == 0 {
                return Some((content.trim().to_string(), i + 1));
            }
            content.push_str(token.text);
        }
        None
    };
    let is_function = |i: usize, name: &str| {
        prelude.get(i).is_some_and(|t| {
            t.kind == Function && t.text[..t.text.len() - 1].eq_ignore_ascii_case(name)
        })
    };

    let mut i = skip_trivia(0);
    let first = prelude.get(i)?;
    let (target, raw_target) = match first.kind {
        TokenKind::String => (unquote(first.text).to_string(), first.text.to_string()),
        Url => (
            url_token_target(first.text).to_string(),
            first.text.to_string(),
        ),
        Function if is_function(i, "url") => {
            let (content, next) = group(i)?;
            let raw = prelude[i..next].iter().map(|t| t.text).collect();
            i = next - 1;
            (unquote(&content).to_string(), raw)
        }
        _ => return None,
    };
    if target.is_empty() {
        return None;
    }
    i = skip_trivia(i + 1);

    let mut qualifiers = Qualifiers::default();
    if prelude
        .get(i)
        .is_some_and(|t| t.kind == Ident && t.text.eq_ignore_ascii_case("layer"))
    {
        qualifiers.layer = Some(std::string::String::new());
        i = skip_trivia(i + 1);
    } else if is_function(i, "layer") {
        let (name, next) = group(i)?;
        qualifiers.layer = Some(name);
        i = skip_trivia(next);
    }
    if is_function(i, "supports") {
        let (condition, next) = group(i)?;
        qualifiers.supports = Some(condition);
        i = skip_trivia(next);
    }
    let media: std::string::String = prelude[i.min(prelude.len())..]
        .iter()
        .map(|t| t.text)
        .collect();
    if !media.trim().is_empty() {
        qualifiers.media = Some(media.trim().to_string());
    }
    Some(Import {
        target,
        raw_target,
        qualifiers,
    })
}

/// Fichier en cours d'expansion : chemin tel qu'affiché et chemin canonique.
struct File<'a> {
    path: &'a Path,
    canonical: &'a Path,
}

struct Bundler {
    entry_dir: Option<PathBuf>,
    /// Chemins canoniques des fichiers en cours d'expansion.
    stack: Vec<PathBuf>,
    warnings: Vec<String>,
    /// `@import` distants à réémettre en tête de sortie.
    hoisted: Vec<String>,
    /// Chemins canoniques de tous les fichiers lus, sans doublon.
    sources: Vec<PathBuf>,
    /// Vrai dès que du contenu local a été émis après l'en-tête de l'entrée :
    /// un `@import` distant ne peut alors plus remonter sans changer l'ordre.
    local_content: bool,
}

impl Bundler {
    /// Retourne le CSS de `file`, imports résolus, et la longueur de son
    /// en-tête : les `@charset` et `@layer …;` qui précèdent tout le reste.
    fn expand(
        &mut self,
        file: &File,
        source: &str,
        inherited: &Qualifiers,
    ) -> Result<(String, usize), CssError> {
        let tokens = tokenize(source);
        let error_at = |token: &Token, kind| CssError {
            path: file.path.to_path_buf(),
            line: token.line,
            column: token.column,
            kind,
        };
        if let Some(token) = first_imbalance(&tokens) {
            return Err(error_at(token, CssErrorKind::Unbalanced));
        }
        let is_entry = self.stack.len() == 1;
        let outside_entry_dir = file.canonical.parent() != self.entry_dir.as_deref();
        let mut out = String::with_capacity(source.len());
        let (mut head_len, mut in_head, mut imports_allowed) = (0, true, true);
        let mut depth = 0usize;
        let mut i = 0;
        while i < tokens.len() {
            let token = tokens[i];
            if depth == 0 && token.kind == TokenKind::AtKeyword {
                let name = token.text[1..].to_ascii_lowercase();
                if name == "import" {
                    if !imports_allowed {
                        return Err(error_at(&token, CssErrorKind::ImportAfterRule));
                    }
                    in_head = false;
                    let invalid = || error_at(&token, CssErrorKind::InvalidImport);
                    let end = statement_end(&tokens, i + 1).ok_or_else(invalid)?;
                    let import = parse_import(&tokens[i + 1..end]).ok_or_else(invalid)?;
                    let content = self
                        .resolve(file, &import, inherited)
                        .map_err(|e| match e {
                            ResolveError::At(kind) => error_at(&token, kind),
                            ResolveError::Nested(error) => error,
                        })?;
                    match content {
                        Some(css) => {
                            out.push_str(&css);
                            out.push('\n');
                        }
                        None => self.warnings.push(format!(
                            "{}:{}:{}: remote @import kept: {}",
                            file.path.display(),
                            token.line,
                            token.column,
                            import.target
                        )),
                    }
                    i = end + 1;
                    continue;
                }
                if (name == "charset" || name == "layer")
                    && let Some(end) = statement_end(&tokens, i + 1)
                {
                    let stop = (end + 1).min(tokens.len());
                    tokens[i..stop].iter().for_each(|t| out.push_str(t.text));
                    if in_head && is_entry {
                        head_len = out.len();
                    } else {
                        self.local_content = true;
                    }
                    i = stop;
                    continue;
                }
            }
            if !is_trivia(token.kind) {
                imports_allowed = false;
                in_head = false;
                self.local_content = true;
                match token.kind {
                    TokenKind::LeftBrace => depth += 1,
                    TokenKind::RightBrace => depth = depth.saturating_sub(1),
                    _ => {}
                }
                if outside_entry_dir
                    && let Some(url) = url_target(&tokens, i)
                    && is_relative_url(&url)
                {
                    self.warnings.push(format!(
                        "{}:{}:{}: relative url() not rebased: {}",
                        file.path.display(),
                        token.line,
                        token.column,
                        url
                    ));
                }
            }
            out.push_str(token.text);
            i += 1;
        }
        Ok((out, head_len))
    }

    /// Contenu à insérer à la place d'un `@import`, ou `None` s'il est distant
    /// (il est alors mis de côté pour la tête de sortie).
    fn resolve(
        &mut self,
        importer: &File,
        import: &Import,
        inherited: &Qualifiers,
    ) -> Result<Option<String>, ResolveError> {
        let combined = inherited.combined_with(&import.qualifiers);
        if is_remote(&import.target) {
            if self.local_content {
                return Err(ResolveError::At(CssErrorKind::RemoteImportAfterContent));
            }
            if combined.unhoistable {
                return Err(ResolveError::At(CssErrorKind::InvalidImport));
            }
            self.hoisted.push(format!(
                "@import {}{};",
                import.raw_target,
                combined.import_suffix()
            ));
            return Ok(None);
        }
        let path = importer
            .path
            .parent()
            .unwrap_or(Path::new(""))
            .join(&import.target);
        let canonical = std::fs::canonicalize(&path).map_err(|e| ResolveError::At(io_kind(&e)))?;
        if self.stack.contains(&canonical) {
            return Err(ResolveError::At(CssErrorKind::ImportCycle));
        }
        let source = read_source(&path).map_err(|kind| match kind {
            CssErrorKind::NotUtf8 => ResolveError::Nested(CssError {
                path: path.clone(),
                line: 1,
                column: 1,
                kind,
            }),
            kind => ResolveError::At(kind),
        })?;
        if !self.sources.contains(&canonical) {
            self.sources.push(canonical.clone());
        }
        self.stack.push(canonical.clone());
        let file = File {
            path: &path,
            canonical: &canonical,
        };
        let expanded = self.expand(&file, &source, &combined);
        self.stack.pop();
        // Même vide, un import local enveloppé déclare sa couche.
        self.local_content = true;
        let (body, _) = expanded.map_err(ResolveError::Nested)?;
        Ok(Some(import.qualifiers.wrap(&body)))
    }
}

enum ResolveError {
    /// Erreur à signaler à l'emplacement de l'`@import`.
    At(CssErrorKind),
    /// Erreur déjà positionnée dans un fichier importé.
    Nested(CssError),
}

/// Si le jeton `index` ouvre une `url()`, retourne sa cible.
fn url_target(tokens: &[Token], index: usize) -> Option<String> {
    let token = tokens[index];
    match token.kind {
        TokenKind::Url => Some(url_token_target(token.text).to_string()),
        TokenKind::Function if token.text.eq_ignore_ascii_case("url(") => tokens[index + 1..]
            .iter()
            .find(|t| !is_trivia(t.kind))
            .filter(|t| t.kind == TokenKind::String)
            .map(|t| unquote(t.text).to_string()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::css::minify;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static NEXT: AtomicUsize = AtomicUsize::new(0);

    /// Crée un dossier temporaire unique contenant `files` et retourne son chemin.
    fn fixture(files: &[(&str, &str)]) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "aurora-bundler-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        for (name, content) in files {
            let path = dir.join(name);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, content).unwrap();
        }
        dir
    }

    fn bundled(dir: &Path) -> String {
        minify(&bundle(&dir.join("main.css")).unwrap().css)
    }

    #[test]
    fn inlines_with_layer() {
        let d = fixture(&[
            (
                "main.css",
                "@layer a, b;\n@import url('./a.css') layer(a);\n.m{x:y}",
            ),
            ("a.css", ".a{c:d}"),
        ]);
        assert_eq!(bundled(&d), "@layer a,b;@layer a{.a{c:d}}.m{x:y}");
    }

    #[test]
    fn plain_string_import_without_layer() {
        let d = fixture(&[("main.css", "@import \"a.css\";"), ("a.css", ".a{c:d}")]);
        assert_eq!(bundled(&d), ".a{c:d}");
    }

    #[test]
    fn import_without_final_semicolon() {
        let d = fixture(&[("main.css", "@import 'a.css'"), ("a.css", ".a{c:d}")]);
        assert_eq!(bundled(&d), ".a{c:d}");
    }

    #[test]
    fn wraps_media_supports_layer_in_order() {
        let d = fixture(&[
            (
                "main.css",
                "@import url(a.css) layer(l) supports(display: grid) screen and (min-width: 1px);",
            ),
            ("a.css", ".a{c:d}"),
        ]);
        assert_eq!(
            bundled(&d),
            "@media screen and (min-width:1px){@supports (display:grid){@layer l{.a{c:d}}}}"
        );
    }

    #[test]
    fn supports_condition_is_not_wrapped_twice() {
        let d = fixture(&[
            ("main.css", "@import 'a.css' supports((a: b) and (c: d));"),
            ("a.css", ".a{}"),
        ]);
        assert_eq!(bundled(&d), "@supports (a:b) and (c:d){.a{}}");
    }

    #[test]
    fn anonymous_layer() {
        let d = fixture(&[("main.css", "@import 'a.css' layer;"), ("a.css", ".a{c:d}")]);
        assert_eq!(bundled(&d), "@layer{.a{c:d}}");
    }

    #[test]
    fn nested_imports_resolve_relative_to_importer() {
        let d = fixture(&[
            ("main.css", "@import 'sub/a.css';"),
            ("sub/a.css", "@import 'b.css';\n.a{}"),
            ("sub/b.css", ".b{}"),
        ]);
        assert_eq!(bundled(&d), ".b{}.a{}");
    }

    #[test]
    fn same_file_imported_twice_is_included_twice() {
        let d = fixture(&[
            ("main.css", "@import 'a.css';@import 'a.css';"),
            ("a.css", ".a{}"),
        ]);
        assert_eq!(bundled(&d), ".a{}.a{}");
    }

    #[test]
    fn cycle_is_an_error_with_position() {
        let d = fixture(&[
            ("main.css", "\n@import 'a.css';"),
            ("a.css", "@import 'main.css';"),
        ]);
        let e = bundle(&d.join("main.css")).err().unwrap();
        assert_eq!(e.kind, CssErrorKind::ImportCycle);
        assert!(e.path.ends_with("a.css"));
        assert_eq!((e.line, e.column), (1, 1));
    }

    #[test]
    fn missing_file_points_at_the_import() {
        let d = fixture(&[("main.css", "/* c */\n  @import 'nope.css';")]);
        let e = bundle(&d.join("main.css")).err().unwrap();
        assert_eq!(e.kind, CssErrorKind::NotFound);
        assert_eq!((e.line, e.column), (2, 3));
        assert!(e.to_string().ends_with("main.css:2:3: file not found"));
    }

    #[test]
    fn missing_entry_is_an_error() {
        let d = fixture(&[("other.css", "")]);
        let e = bundle(&d.join("main.css")).err().unwrap();
        assert_eq!(e.kind, CssErrorKind::NotFound);
        assert_eq!((e.line, e.column), (1, 1));
    }

    #[test]
    fn import_after_rule_is_an_error() {
        let d = fixture(&[("main.css", ".a{}\n@import 'a.css';"), ("a.css", "")]);
        let e = bundle(&d.join("main.css")).err().unwrap();
        assert_eq!(e.kind, CssErrorKind::ImportAfterRule);
        assert_eq!((e.line, e.column), (2, 1));
    }

    #[test]
    fn import_without_target_is_invalid() {
        let d = fixture(&[("main.css", "@import layer(a);")]);
        let e = bundle(&d.join("main.css")).err().unwrap();
        assert_eq!(e.kind, CssErrorKind::InvalidImport);
    }

    #[test]
    fn remote_import_is_hoisted_and_warned() {
        let d = fixture(&[
            ("main.css", "@layer t;\n@import 'a.css' layer(t);"),
            ("a.css", "@import url(https://example.org/f.css);\n.a{}"),
        ]);
        let b = bundle(&d.join("main.css")).unwrap();
        assert_eq!(
            minify(&b.css),
            "@layer t;@import url(https://example.org/f.css) layer(t);@layer t{.a{}}"
        );
        assert_eq!(b.warnings.len(), 1);
        assert!(b.warnings[0].contains("remote @import kept: https://example.org/f.css"));
    }

    #[test]
    fn bom_is_ignored_and_non_utf8_is_an_error() {
        let d = fixture(&[("main.css", "\u{feff}.a{}")]);
        assert_eq!(bundled(&d), ".a{}");
        std::fs::write(d.join("bad.css"), [0xff, 0xfe, b'a']).unwrap();
        let e = bundle(&d.join("bad.css")).err().unwrap();
        assert_eq!(e.kind, CssErrorKind::NotUtf8);
    }

    #[test]
    fn relative_url_in_subfolder_warns() {
        let d = fixture(&[
            ("main.css", "@import 'sub/a.css';"),
            (
                "sub/a.css",
                ".a{b:url(img.png);c:url(data:x);d:url(https://e.org/i.png);e:url('#f')}",
            ),
        ]);
        let b = bundle(&d.join("main.css")).unwrap();
        assert_eq!(b.warnings.len(), 1);
        assert!(b.warnings[0].contains("relative url() not rebased: img.png"));
    }

    #[test]
    fn import_inside_string_or_comment_is_ignored() {
        let d = fixture(&[(
            "main.css",
            "/* @import 'x.css'; */ a{content:\"@import 'y.css';\"}",
        )]);
        assert!(bundle(&d.join("main.css")).is_ok());
    }

    #[test]
    fn truncated_or_unbalanced_import_is_an_error() {
        for content in [
            ".a{color:red",
            ".a{} /* oops",
            ".a{b:\"x",
            ".a{b:url(x",
            ".a{}}",
            "a{b:(}",
        ] {
            let d = fixture(&[
                ("main.css", "@import 'a.css' layer(x);\n.m{k:v}"),
                ("a.css", content),
            ]);
            let e = bundle(&d.join("main.css")).err().expect(content);
            assert_eq!(e.kind, CssErrorKind::Unbalanced, "{content}");
            assert!(e.path.ends_with("a.css"), "{content}");
        }
    }

    #[test]
    fn unbalanced_error_points_at_the_unclosed_block() {
        let d = fixture(&[("main.css", ".a{}\n .b {color:red")]);
        let e = bundle(&d.join("main.css")).err().unwrap();
        assert_eq!((e.kind, e.line, e.column), (CssErrorKind::Unbalanced, 2, 5));
    }

    #[test]
    fn remote_import_after_local_content_is_an_error() {
        let d = fixture(&[
            (
                "main.css",
                "@import 'a.css' layer(a);\n@import url(https://example.org/x.css) layer(b);",
            ),
            ("a.css", ""),
        ]);
        let e = bundle(&d.join("main.css")).err().unwrap();
        assert_eq!(e.kind, CssErrorKind::RemoteImportAfterContent);
        assert_eq!((e.line, e.column), (2, 1));
    }

    #[test]
    fn bundle_lists_every_source_file() {
        let d = fixture(&[("main.css", "@import 'sub/a.css';"), ("sub/a.css", ".a{}")]);
        let b = bundle(&d.join("main.css")).unwrap();
        let canonical = d.canonicalize().unwrap();
        assert_eq!(
            b.sources,
            [canonical.join("main.css"), canonical.join("sub/a.css")]
        );
    }
}
