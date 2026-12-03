//! Générateur de site statique.
//!
//! ```text
//! <src>/pages/      pages `.md` et `.html` ; tout autre fichier est copié tel quel
//! <src>/layouts/    gabarits (`default.html` par défaut)
//! <src>/partials/   fragments inclus par `{{> nom }}`
//! <src>/site.conf   variables communes à toutes les pages (`clé: valeur`)
//! ```
//!
//! Si `site.conf` donne l'`url` du site, chaque page reçoit son adresse
//! `canonical` et un `sitemap.xml` est écrit (`sitemap: false` en exclut une page).
//!
//! Une page peut commencer par un en-tête `clé: valeur` entre deux lignes `---`.
//! `title` fixe le titre, `layout` choisit le gabarit (`none` pour s'en passer),
//! toute autre clé devient une variable.
//!
//! Dans les gabarits, les fragments et les pages HTML : `{{ nom }}` insère une
//! variable échappée, `{{ content }}` le contenu de la page, `{{> nom }}` un
//! fragment, `\{{` une double accolade littérale. Variables fournies : `title`,
//! `content`, `url` (chemin de la page) et `root` (préfixe relatif vers la racine
//! du site). Le corps d'une page Markdown n'est un gabarit que si son en-tête
//! contient `template: true`.

use std::collections::HashMap;
use std::fmt;
use std::path::{Component, Path, PathBuf};

use crate::markdown;

const DEFAULT_LAYOUT: &str = "default";
const NO_LAYOUT: &str = "none";
const SITEMAP: &str = "sitemap.xml";
const WELL_KNOWN: &str = ".well-known";

/// Ce qu'une construction a produit.
#[derive(Debug, PartialEq, Eq)]
pub struct Report {
    pub pages: usize,
    pub copied: usize,
}

/// Erreur de construction, déjà positionnée (`fichier:ligne: message`).
#[derive(Debug)]
pub struct SiteError(String);

impl fmt::Display for SiteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for SiteError {}

fn io_error(path: &Path, error: std::io::Error) -> SiteError {
    SiteError(format!("{}: {error}", path.display()))
}

/// Erreur dans un gabarit, un fragment ou une page HTML.
struct TemplateError {
    file: PathBuf,
    line: usize,
    message: String,
}

/// Construit le site décrit par `src` dans le dossier `out`.
pub fn build(src: &Path, out: &Path) -> Result<Report, SiteError> {
    let pages_dir = src.join("pages");
    if !pages_dir.is_dir() {
        return Err(SiteError(format!(
            "{}: pages directory not found",
            pages_dir.display()
        )));
    }
    let (absolute_src, absolute_out) = (absolute(src), absolute(out));
    if absolute_out.starts_with(&absolute_src) {
        return Err(SiteError(format!(
            "{}: output directory must not be inside the source directory",
            out.display()
        )));
    }
    if absolute_src.starts_with(&absolute_out) {
        return Err(SiteError(format!(
            "{}: output directory must not contain the source directory",
            out.display()
        )));
    }

    let mut files = Vec::new();
    collect(&pages_dir, &mut files)?;
    files.sort();

    let site = Site {
        src,
        config: configuration(&src.join("site.conf"))?,
    };
    // Adresses des pages à inscrire dans sitemap.xml.
    let mut sitemap = Vec::new();
    let mut report = Report {
        pages: 0,
        copied: 0,
    };
    // Page de sortie → source, pour refuser deux sources d'une même page.
    let mut produced: HashMap<PathBuf, PathBuf> = HashMap::new();
    for source in &files {
        let relative = source.strip_prefix(&pages_dir).unwrap();
        let kind = source.extension().and_then(|e| e.to_str());
        let is_page = matches!(kind, Some("md" | "html"));
        let target = if is_page {
            relative.with_extension("html")
        } else {
            relative.to_path_buf()
        };
        if let Some(other) = produced.insert(target.clone(), source.clone()) {
            return Err(SiteError(format!(
                "{}: {} is also produced by {}",
                source.display(),
                target.display(),
                other.display()
            )));
        }
        let destination = out.join(&target);
        if let Some(parent) = destination.parent() {
            std::fs::create_dir_all(parent).map_err(|e| io_error(parent, e))?;
        }
        if is_page {
            let page = site.page(source, &target, kind == Some("md"))?;
            std::fs::write(&destination, page.html).map_err(|e| io_error(&destination, e))?;
            sitemap.extend(page.sitemap_entry);
            report.pages += 1;
        } else {
            std::fs::copy(source, &destination).map_err(|e| io_error(source, e))?;
            report.copied += 1;
        }
    }
    // Un sitemap écrit à la main dans `pages/` garde la priorité.
    if !sitemap.is_empty() && !produced.contains_key(Path::new(SITEMAP)) {
        let mut xml = String::from(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
        );
        for address in &sitemap {
            xml.push_str("<url><loc>");
            push_escaped(&mut xml, address);
            xml.push_str("</loc></url>\n");
        }
        xml.push_str("</urlset>\n");
        let destination = out.join(SITEMAP);
        std::fs::write(&destination, xml).map_err(|e| io_error(&destination, e))?;
    }
    Ok(report)
}

/// Variables de `site.conf` : une ligne `clé: valeur` par variable.
fn configuration(file: &Path) -> Result<HashMap<String, String>, SiteError> {
    let Ok(text) = std::fs::read_to_string(file) else {
        return Ok(HashMap::new());
    };
    let mut config = HashMap::new();
    for (index, line) in text.lines().enumerate() {
        if let Some((key, value)) = pair(line, index + 1, file)? {
            config.insert(key, value);
        }
    }
    Ok(config)
}

/// Lit une ligne `clé: valeur` ; `None` pour une ligne vide ou un commentaire `#`.
fn pair(line: &str, number: usize, file: &Path) -> Result<Option<(String, String)>, SiteError> {
    let content = line.trim();
    if content.is_empty() || content.starts_with('#') {
        return Ok(None);
    }
    let (key, value) = content
        .split_once(':')
        .filter(|(key, _)| {
            !key.is_empty()
                && key
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        })
        .ok_or_else(|| {
            SiteError(format!(
                "{}:{number}: expected `key: value`",
                file.display()
            ))
        })?;
    let value = value.trim();
    let unquoted = value
        .strip_prefix('"')
        .and_then(|v| v.strip_suffix('"'))
        .unwrap_or(value);
    Ok(Some((key.to_string(), unquoted.to_string())))
}

/// Chemin absolu et résolu, même si la fin du chemin n'existe pas encore.
fn absolute(path: &Path) -> PathBuf {
    let mut missing = Vec::new();
    let mut existing = path;
    loop {
        if let Ok(resolved) = existing.canonicalize() {
            return missing.iter().rev().fold(resolved, |p, part| p.join(part));
        }
        match (existing.parent(), existing.file_name()) {
            (Some(parent), Some(name)) => {
                missing.push(name.to_os_string());
                // Un parent vide désigne le dossier courant.
                existing = if parent.as_os_str().is_empty() {
                    Path::new(".")
                } else {
                    parent
                };
            }
            _ => return path.to_path_buf(),
        }
    }
}

/// Fichiers de `dir`, récursivement, sans les fichiers et dossiers cachés
/// (`.well-known/` excepté : c'est un dossier que le site doit servir).
fn collect(dir: &Path, files: &mut Vec<PathBuf>) -> Result<(), SiteError> {
    for entry in std::fs::read_dir(dir).map_err(|e| io_error(dir, e))? {
        let path = entry.map_err(|e| io_error(dir, e))?.path();
        let hidden = path
            .file_name()
            .is_some_and(|name| name != WELL_KNOWN && name.to_string_lossy().starts_with('.'));
        if hidden {
            continue;
        }
        if path.is_dir() {
            collect(&path, files)?;
        } else {
            files.push(path);
        }
    }
    Ok(())
}

/// En-tête d'une page : ses paires clé/valeur, le corps, et la ligne où il commence.
type FrontMatter<'a> = (Vec<(String, String)>, &'a str, usize);

fn front_matter<'a>(text: &'a str, file: &Path) -> Result<FrontMatter<'a>, SiteError> {
    let at =
        |line: usize, message: &str| SiteError(format!("{}:{line}: {message}", file.display()));
    let mut lines = text.split_inclusive('\n');
    if lines.next().map(str::trim_end) != Some("---") {
        return Ok((Vec::new(), text, 1));
    }
    let mut pairs = Vec::new();
    let mut offset = text.split_inclusive('\n').next().map_or(0, str::len);
    for (index, line) in lines.enumerate() {
        let number = index + 2;
        offset += line.len();
        if line.trim() == "---" {
            return Ok((pairs, &text[offset..], number + 1));
        }
        pairs.extend(pair(line, number, file)?);
    }
    Err(at(1, "front matter is not closed by `---`"))
}

struct Site<'a> {
    src: &'a Path,
    /// Variables de `site.conf`, communes à toutes les pages.
    config: HashMap<String, String>,
}

/// Page construite.
struct Page {
    html: String,
    /// Adresse à inscrire dans sitemap.xml, si le site a une `url` et que la
    /// page ne s'y oppose pas (`sitemap: false`).
    sitemap_entry: Option<String>,
}

impl Site<'_> {
    /// HTML final d'une page.
    fn page(&self, source: &Path, target: &Path, is_markdown: bool) -> Result<Page, SiteError> {
        let text = std::fs::read_to_string(source).map_err(|e| io_error(source, e))?;
        let (pairs, body, body_line) = front_matter(&text, source)?;
        // L'en-tête de la page l'emporte sur la configuration du site.
        let mut vars = self.config.clone();
        vars.extend(pairs);

        let depth = target.components().count().saturating_sub(1);
        vars.insert("root".to_string(), "../".repeat(depth));
        let url = url_of(target);
        // Adresse du site, toujours terminée par une barre oblique.
        let site_url = self
            .config
            .get("url")
            .map(|base| format!("{}/", base.trim_end_matches('/')));
        let canonical = site_url.as_ref().map(|base| {
            let path = url.strip_suffix("index.html").unwrap_or(&url);
            format!("{base}{path}")
        });
        if let Some(site_url) = site_url {
            vars.insert("site_url".to_string(), site_url);
        }
        if let Some(canonical) = &canonical {
            vars.insert("canonical".to_string(), canonical.clone());
        }
        let sitemap_entry = canonical.filter(|_| vars.get("sitemap").is_none_or(|v| v != "false"));
        vars.insert("url".to_string(), url);
        let fallback_title = || {
            source
                .file_stem()
                .map(|stem| stem.to_string_lossy().into_owned())
                .unwrap_or_default()
        };

        let with_page = |error: TemplateError| {
            let suffix = if error.file == source {
                String::new()
            } else {
                format!(" (page {})", source.display())
            };
            SiteError(format!(
                "{}:{}: {}{suffix}",
                error.file.display(),
                error.line,
                error.message
            ))
        };

        let content = if is_markdown {
            // `template: true` : les variables sont remplacées avant la conversion.
            let rendered;
            let body = if vars.get("template").is_some_and(|v| v == "true") {
                let mut stack = Vec::new();
                rendered = self
                    .render(body, source, body_line, &vars, &mut stack)
                    .map_err(with_page)?;
                rendered.as_str()
            } else {
                body
            };
            let html = rewrite_markdown_links(&markdown::to_html(body));
            if !vars.contains_key("title") {
                let title = first_heading(&html).unwrap_or_else(fallback_title);
                vars.insert("title".to_string(), title);
            }
            html
        } else {
            vars.entry("title".to_string())
                .or_insert_with(fallback_title);
            let mut stack = Vec::new();
            self.render(body, source, body_line, &vars, &mut stack)
                .map_err(with_page)?
        };

        let layout = vars
            .get("layout")
            .map_or(DEFAULT_LAYOUT, String::as_str)
            .to_string();
        if layout == NO_LAYOUT {
            return Ok(Page {
                html: content,
                sitemap_entry,
            });
        }
        let layouts = self.src.join("layouts");
        let layout_file = layouts.join(format!("{layout}.html"));
        let template = std::fs::read_to_string(&layout_file).map_err(|_| {
            SiteError(format!(
                "{}: layout `{layout}` not found in {} (use `layout: none` for a page without layout)",
                source.display(),
                layouts.display()
            ))
        })?;
        vars.insert("content".to_string(), content);
        let mut stack = Vec::new();
        let html = self
            .render(&template, &layout_file, 1, &vars, &mut stack)
            .map_err(with_page)?;
        Ok(Page {
            html,
            sitemap_entry,
        })
    }

    /// Remplace les `{{ … }}` de `text`. `stack` liste les fragments en cours
    /// d'inclusion, pour détecter les cycles.
    fn render(
        &self,
        text: &str,
        file: &Path,
        first_line: usize,
        vars: &HashMap<String, String>,
        stack: &mut Vec<String>,
    ) -> Result<String, TemplateError> {
        let mut out = String::with_capacity(text.len());
        let mut rest = text;
        let mut consumed = 0;
        while let Some(open) = rest.find("{{") {
            let error = |message: String| TemplateError {
                file: file.to_path_buf(),
                line: first_line + text[..consumed + open].matches('\n').count(),
                message,
            };
            if rest[..open].ends_with('\\') {
                out.push_str(&rest[..open - 1]);
                out.push_str("{{");
                consumed += open + 2;
                rest = &rest[open + 2..];
                continue;
            }
            out.push_str(&rest[..open]);
            let close = rest[open..]
                .find("}}")
                .ok_or_else(|| error("unclosed `{{`".to_string()))?;
            let tag = rest[open + 2..open + close].trim();
            if let Some(name) = tag.strip_prefix('>').map(str::trim) {
                if stack.iter().any(|included| included == name) {
                    return Err(error(format!("partial `{name}` includes itself")));
                }
                let partials = self.src.join("partials");
                let partial_file = partials.join(format!("{name}.html"));
                let partial = std::fs::read_to_string(&partial_file).map_err(|_| {
                    error(format!(
                        "partial `{name}` not found in {}",
                        partials.display()
                    ))
                })?;
                stack.push(name.to_string());
                let rendered = self.render(&partial, &partial_file, 1, vars, stack)?;
                stack.pop();
                // Le saut de ligne final du fichier n'appartient pas au fragment.
                out.push_str(rendered.strip_suffix('\n').unwrap_or(&rendered));
            } else {
                // `{{ nom | filtre }}` : le filtre choisit l'échappement.
                let (name, filter) = match tag.split_once('|') {
                    Some((name, filter)) => (name.trim(), Some(filter.trim())),
                    None => (tag, None),
                };
                let value = vars
                    .get(name)
                    .ok_or_else(|| error(format!("unknown variable `{name}`")))?;
                match filter {
                    Some("json") => push_json_escaped(&mut out, value),
                    Some(other) => return Err(error(format!("unknown filter `{other}`"))),
                    None if name == "content" => out.push_str(value),
                    None => push_escaped(&mut out, value),
                }
            }
            consumed += open + close + 2;
            rest = &rest[open + close + 2..];
        }
        out.push_str(rest);
        Ok(out)
    }
}

fn push_escaped(out: &mut String, value: &str) {
    for c in value.chars() {
        match c {
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '&' => out.push_str("&amp;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }
}

/// Échappe `value` pour une chaîne JSON placée dans un `<script>` : `<`, `>` et
/// `&` sont écrits en `\uXXXX`, pour qu'aucune valeur ne puisse fermer la balise.
fn push_json_escaped(out: &mut String, value: &str) {
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '<' | '>' | '&' => out.push_str(&format!("\\u{:04x}", c as u32)),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            _ => out.push(c),
        }
    }
}

/// Chemin de la page dans le site, avec des `/` quel que soit le système.
fn url_of(target: &Path) -> String {
    let parts: Vec<String> = target
        .components()
        .filter_map(|part| match part {
            Component::Normal(name) => Some(name.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect();
    parts.join("/")
}

/// Texte du premier `<h1>` d'un fragment HTML, sans balises ni entités de base.
fn first_heading(html: &str) -> Option<String> {
    let start = html.find("<h1")?;
    let open_end = start + html[start..].find('>')? + 1;
    let inner = &html[open_end..open_end + html[open_end..].find("</h1>")?];
    let mut text = String::new();
    let mut in_tag = false;
    for c in inner.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => text.push(c),
            _ => {}
        }
    }
    Some(
        text.replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&quot;", "\"")
            .replace("&amp;", "&"),
    )
}

/// Fait pointer les liens relatifs vers des pages `.md` sur leur version `.html`.
fn rewrite_markdown_links(html: &str) -> String {
    const ATTRIBUTE: &str = "href=\"";
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(at) = rest.find(ATTRIBUTE) {
        let value_start = at + ATTRIBUTE.len();
        let Some(length) = rest[value_start..].find('"') else {
            break;
        };
        let value = &rest[value_start..value_start + length];
        let path_end = value.find(['#', '?']).unwrap_or(value.len());
        let (path, suffix) = value.split_at(path_end);
        out.push_str(&rest[..value_start]);
        match path.strip_suffix(".md") {
            Some(stem) if !path.contains(':') && !path.starts_with('/') => {
                out.push_str(stem);
                out.push_str(".html");
                out.push_str(suffix);
            }
            _ => out.push_str(value),
        }
        rest = &rest[value_start + length..];
    }
    out.push_str(rest);
    out
}
