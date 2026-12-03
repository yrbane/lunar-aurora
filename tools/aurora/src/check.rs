//! Contrôle d'un site construit.
//!
//! Pour chaque page `.html` du dossier :
//! - liens et ressources locales (`href`, `src`) : le fichier visé existe, et
//!   l'ancre `#id` aussi ;
//! - aucune ressource chargée chez un tiers (scripts, styles, images, cadres) ;
//!   les liens sortants ordinaires restent permis ;
//! - bases de la page : `<html lang>`, `<meta charset>`, `<meta name="viewport">`,
//!   `<title>` non vide ;
//! - `alt` présent sur chaque `<img>` (vide pour une image décorative) ;
//! - pas d'`id` en double.

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::path::{Path, PathBuf};

/// Un défaut trouvé dans une page.
#[derive(Debug)]
pub struct Problem {
    pub file: PathBuf,
    pub line: usize,
    pub message: String,
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}: {}", self.file.display(), self.line, self.message)
    }
}

/// Résultat d'un contrôle.
#[derive(Debug)]
pub struct Report {
    pub pages: usize,
    pub problems: Vec<Problem>,
}

/// Balise ouvrante d'une page.
struct Tag {
    name: String,
    attributes: Vec<(String, String)>,
    line: usize,
    /// Texte contenu, pour les éléments lus d'un bloc (`<title>`).
    text: String,
}

impl Tag {
    fn attribute(&self, name: &str) -> Option<&str> {
        self.attributes
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }
}

/// Éléments dont le contenu n'est pas du balisage.
const RAW_TEXT: [&str; 4] = ["script", "style", "title", "textarea"];

/// `rel` des `<link>` qui déclenchent un chargement ou une connexion.
const LOADING_RELS: [&str; 7] = [
    "stylesheet",
    "preload",
    "modulepreload",
    "icon",
    "manifest",
    "preconnect",
    "dns-prefetch",
];

/// Contrôle toutes les pages `.html` de `dir`.
pub fn check(dir: &Path) -> std::io::Result<Report> {
    let root = dir.canonicalize()?;
    let mut files = Vec::new();
    collect(dir, &mut files)?;
    files.sort();

    let mut pages = Vec::new();
    for file in files {
        let tags = tags(&std::fs::read_to_string(&file)?);
        pages.push((file, tags));
    }
    // Ancres de chaque page, pour les liens `page.html#ancre`.
    let anchors: HashMap<PathBuf, HashSet<&str>> = pages
        .iter()
        .filter_map(|(file, tags)| Some((file.canonicalize().ok()?, anchors_of(tags))))
        .collect();

    let mut problems = Vec::new();
    for (file, tags) in &pages {
        let mut found = Vec::new();
        basics(tags, &mut found);
        elements(tags, &mut found);
        links(file, tags, &root, &anchors, &mut found);
        found.sort_by_key(|(line, _)| *line);
        problems.extend(found.into_iter().map(|(line, message)| Problem {
            file: file.clone(),
            line,
            message,
        }));
    }
    Ok(Report {
        pages: pages.len(),
        problems,
    })
}

/// Pages `.html` de `dir`, récursivement, sans les fichiers et dossiers cachés.
fn collect(dir: &Path, files: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        let hidden = path
            .file_name()
            .is_some_and(|name| name.to_string_lossy().starts_with('.'));
        if hidden {
            continue;
        }
        if path.is_dir() {
            collect(&path, files)?;
        } else if path.extension().is_some_and(|e| e == "html") {
            files.push(path);
        }
    }
    Ok(())
}

fn anchors_of(tags: &[Tag]) -> HashSet<&str> {
    tags.iter()
        .flat_map(|tag| {
            let name = (tag.name == "a").then(|| tag.attribute("name")).flatten();
            [tag.attribute("id"), name]
        })
        .flatten()
        .collect()
}

type Found = Vec<(usize, String)>;

fn basics(tags: &[Tag], found: &mut Found) {
    match tags.iter().find(|tag| tag.name == "html") {
        None => found.push((1, "missing <html> element".to_string())),
        Some(html)
            if html
                .attribute("lang")
                .is_none_or(|lang| lang.trim().is_empty()) =>
        {
            found.push((html.line, "<html> has no lang attribute".to_string()));
        }
        Some(_) => {}
    }
    let meta = |test: &dyn Fn(&Tag) -> bool| tags.iter().any(|tag| tag.name == "meta" && test(tag));
    if !meta(&|tag| tag.attribute("charset").is_some()) {
        found.push((1, "missing <meta charset>".to_string()));
    }
    if !meta(&|tag| {
        tag.attribute("name")
            .is_some_and(|n| n.eq_ignore_ascii_case("viewport"))
    }) {
        found.push((1, "missing <meta name=\"viewport\">".to_string()));
    }
    match tags.iter().find(|tag| tag.name == "title") {
        None => found.push((1, "missing <title>".to_string())),
        Some(title) if title.text.trim().is_empty() => {
            found.push((title.line, "<title> is empty".to_string()));
        }
        Some(_) => {}
    }
}

fn elements(tags: &[Tag], found: &mut Found) {
    let mut ids: HashMap<&str, usize> = HashMap::new();
    for tag in tags {
        if tag.name == "img" && tag.attribute("alt").is_none() {
            found.push((tag.line, "<img> has no alt attribute".to_string()));
        }
        if let Some(id) = tag.attribute("id") {
            match ids.get(id) {
                Some(first) => found.push((
                    tag.line,
                    format!("duplicate id: {id} (first at line {first})"),
                )),
                None => {
                    ids.insert(id, tag.line);
                }
            }
        }
    }
}

fn is_remote(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("//")
}

/// Vrai pour `mailto:`, `tel:`, `data:`… : rien à vérifier sur le disque.
fn has_scheme(url: &str) -> bool {
    url.split(['/', '?', '#'])
        .next()
        .is_some_and(|start| start.contains(':'))
}

fn links(
    file: &Path,
    tags: &[Tag],
    root: &Path,
    anchors: &HashMap<PathBuf, HashSet<&str>>,
    found: &mut Found,
) {
    for tag in tags {
        for attribute in ["href", "src"] {
            let Some(url) = tag.attribute(attribute).map(str::trim) else {
                continue;
            };
            if is_remote(url) {
                let loads = attribute == "src"
                    || (tag.name == "link"
                        && tag.attribute("rel").is_some_and(|rel| {
                            rel.split_ascii_whitespace()
                                .any(|r| LOADING_RELS.iter().any(|l| r.eq_ignore_ascii_case(l)))
                        }));
                if loads {
                    found.push((tag.line, format!("third-party resource: {url}")));
                }
                continue;
            }
            if url.is_empty() || url == "#" || has_scheme(url) {
                continue;
            }
            let (path, fragment) = url.split_once('#').unwrap_or((url, ""));
            let path = path.split('?').next().unwrap_or(path);
            let target = if path.is_empty() {
                file.to_path_buf()
            } else {
                let decoded = percent_decode(path);
                let base = match decoded.strip_prefix('/') {
                    Some(absolute) => root.join(absolute),
                    None => file.parent().unwrap_or(root).join(&decoded),
                };
                if base.is_dir() {
                    base.join("index.html")
                } else {
                    base
                }
            };
            if !target.is_file() {
                found.push((tag.line, format!("broken link: {url}")));
                continue;
            }
            let known = target
                .canonicalize()
                .ok()
                .and_then(|page| anchors.get(&page));
            if let Some(ids) = known
                && !fragment.is_empty()
                && !ids.contains(percent_decode(fragment).as_str())
            {
                found.push((tag.line, format!("missing anchor: {url}")));
            }
        }
    }
}

/// Décode les `%XX` d'un chemin d'URL.
fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = (bytes[i] == b'%')
            .then(|| text.get(i + 1..i + 3))
            .flatten()
            .and_then(|pair| u8::from_str_radix(pair, 16).ok());
        match hex {
            Some(byte) => {
                out.push(byte);
                i += 3;
            }
            None => {
                out.push(bytes[i]);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn decode_entities(value: &str) -> String {
    if !value.contains('&') {
        return value.to_string();
    }
    value
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

/// Balises ouvrantes d'un document HTML, dans l'ordre. Commentaires, scripts,
/// styles et balises fermantes sont ignorés.
fn tags(html: &str) -> Vec<Tag> {
    // Même longueur en octets que `html` : les positions sont interchangeables.
    let lower = html.to_ascii_lowercase();
    let bytes = html.as_bytes();
    let mut tags = Vec::new();
    let (mut i, mut line, mut counted) = (0, 1, 0);
    while let Some(offset) = html[i..].find('<') {
        let start = i + offset;
        let rest = &html[start..];
        if rest.starts_with("<!--") {
            i = rest.find("-->").map_or(html.len(), |end| start + end + 3);
            continue;
        }
        let Some(&first) = bytes.get(start + 1) else {
            break;
        };
        if matches!(first, b'/' | b'!' | b'?') {
            i = rest.find('>').map_or(html.len(), |end| start + end + 1);
            continue;
        }
        if !first.is_ascii_alphabetic() {
            i = start + 1;
            continue;
        }
        line += html[counted..start].matches('\n').count();
        counted = start;

        let mut j = start + 1;
        while j < bytes.len() && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'-') {
            j += 1;
        }
        let name = lower[start + 1..j].to_string();
        let mut attributes = Vec::new();
        loop {
            while j < bytes.len() && (bytes[j].is_ascii_whitespace() || bytes[j] == b'/') {
                j += 1;
            }
            if j >= bytes.len() {
                break;
            }
            if bytes[j] == b'>' {
                j += 1;
                break;
            }
            let key_start = j;
            while j < bytes.len()
                && !bytes[j].is_ascii_whitespace()
                && !matches!(bytes[j], b'=' | b'>' | b'/')
            {
                j += 1;
            }
            let key = lower[key_start..j].to_string();
            while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                j += 1;
            }
            let mut value = "";
            if bytes.get(j) == Some(&b'=') {
                j += 1;
                while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                    j += 1;
                }
                match bytes.get(j) {
                    Some(&quote @ (b'"' | b'\'')) => {
                        let end = html[j + 1..]
                            .find(quote as char)
                            .map_or(html.len(), |end| j + 1 + end);
                        value = &html[j + 1..end];
                        j = (end + 1).min(html.len());
                    }
                    _ => {
                        let value_start = j;
                        while j < bytes.len() && !bytes[j].is_ascii_whitespace() && bytes[j] != b'>'
                        {
                            j += 1;
                        }
                        value = &html[value_start..j];
                    }
                }
            }
            // Un `=` isolé a déjà été consommé avec sa valeur : rien à retenir.
            if !key.is_empty() {
                attributes.push((key, decode_entities(value)));
            }
        }

        let mut text = String::new();
        if RAW_TEXT.contains(&name.as_str()) {
            let close = lower[j..]
                .find(&format!("</{name}"))
                .map_or(html.len(), |end| j + end);
            text = html[j..close].to_string();
            j = close;
        }
        tags.push(Tag {
            name,
            attributes,
            line,
            text,
        });
        i = j;
    }
    tags
}

#[cfg(test)]
mod tests {
    use super::tags;

    /// Une page coupée n'importe où (balise, attribut ou guillemet non fermés)
    /// se lit quand même, sans panique.
    #[test]
    fn truncated_pages_never_panic() {
        let page = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/index.html");
        let html = std::fs::read_to_string(page).unwrap();
        for (cut, _) in html.char_indices().step_by(5) {
            tags(&html[..cut]);
            tags(&html[cut..]);
        }
        tags("<a href=\"é");
        tags("<p =x é>");
        tags("<title>é");
        tags("<");
    }
}
