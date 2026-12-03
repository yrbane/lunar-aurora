//! Conversion Markdown → HTML, sans dépendance.
//!
//! Sous-ensemble pris en charge : titres `#` (avec ancre), paragraphes, blocs de
//! code clôturés, listes à puces et numérotées (imbriquées), citations, filets,
//! tableaux, blocs HTML, et en ligne : gras, italique, code, liens, images.
//!
//! Le Markdown est un contenu d'auteur, de confiance : le HTML qu'il contient
//! est recopié tel quel. Ne convertissez pas ici un texte venu d'un tiers.
//!
//! Écarts assumés avec CommonMark : toute ligne qui commence par une balise ouvre
//! un bloc HTML (jusqu'à la ligne vide suivante) ; pas de bloc de code par
//! indentation, pas de titre souligné, pas de lien par référence.

use std::collections::HashMap;

/// Convertit un document Markdown en fragment HTML.
pub fn to_html(source: &str) -> String {
    let lines: Vec<&str> = source.lines().collect();
    let mut renderer = Renderer {
        anchors: HashMap::new(),
    };
    let mut out = String::new();
    renderer.blocks(&lines, &mut out);
    out
}

struct Renderer {
    /// Nombre d'occurrences de chaque ancre de titre, pour numéroter les doublons.
    anchors: HashMap<String, usize>,
}

/// Puce ou numéro en tête de ligne.
struct Marker {
    indent: usize,
    /// Numéro pour une liste ordonnée, `None` pour une liste à puces.
    number: Option<u32>,
    /// Colonne où commence le contenu de l'élément.
    content: usize,
}

fn indent_of(line: &str) -> usize {
    line.len() - line.trim_start_matches(' ').len()
}

fn is_blank(line: &str) -> bool {
    line.trim().is_empty()
}

fn list_marker(line: &str) -> Option<Marker> {
    let indent = indent_of(line);
    let rest = &line[indent..];
    if ["- ", "* ", "+ "]
        .iter()
        .any(|bullet| rest.starts_with(bullet))
    {
        return Some(Marker {
            indent,
            number: None,
            content: indent + 2,
        });
    }
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    if (1..=9).contains(&digits) && rest[digits..].starts_with(". ") {
        return Some(Marker {
            indent,
            number: rest[..digits].parse().ok(),
            content: indent + digits + 2,
        });
    }
    None
}

/// Niveau et texte d'un titre `# …`.
fn heading(line: &str) -> Option<(usize, &str)> {
    let rest = line.trim_start_matches(' ');
    let level = rest.bytes().take_while(|&b| b == b'#').count();
    let text = &rest[level..];
    ((1..=6).contains(&level) && (text.is_empty() || text.starts_with(' ')))
        .then(|| (level, text.trim()))
}

/// Longueur de la clôture et langage d'une ligne ```` ``` ````.
fn fence(line: &str) -> Option<(usize, &str)> {
    let rest = line.trim_start_matches(' ');
    let ticks = rest.bytes().take_while(|&b| b == b'`').count();
    (ticks >= 3).then(|| (ticks, rest[ticks..].trim()))
}

fn is_rule(line: &str) -> bool {
    let text = line.trim();
    text.len() >= 3
        && ['-', '*', '_']
            .iter()
            .any(|&mark| text.chars().all(|c| c == mark))
}

fn is_quote(line: &str) -> bool {
    line.trim_start_matches(' ').starts_with('>')
}

fn is_html_start(line: &str) -> bool {
    let mut chars = line.trim_start().chars();
    chars.next() == Some('<')
        && chars
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '/' || c == '!')
        && autolink_target(line.trim_start()).is_none()
}

/// Cellules d'une ligne de tableau ; `\|` y vaut une barre littérale.
fn table_cells(line: &str) -> Vec<String> {
    let text = line.trim();
    let text = text.strip_prefix('|').unwrap_or(text);
    let mut cells = vec![String::new()];
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' if chars.peek() == Some(&'|') => {
                chars.next();
                cells.last_mut().unwrap().push('|');
            }
            '|' => cells.push(String::new()),
            _ => cells.last_mut().unwrap().push(c),
        }
    }
    // Une barre finale ne crée pas de cellule vide.
    if cells.len() > 1 && cells.last().is_some_and(|cell| cell.trim().is_empty()) {
        cells.pop();
    }
    cells.iter().map(|cell| cell.trim().to_string()).collect()
}

fn is_table_separator(line: &str) -> bool {
    line.contains('-')
        && table_cells(line).iter().all(|cell| {
            let dashes = cell.trim_start_matches(':').trim_end_matches(':');
            !dashes.is_empty() && dashes.chars().all(|c| c == '-')
        })
}

/// Vrai si la ligne interrompt un paragraphe en cours.
fn interrupts_paragraph(line: &str) -> bool {
    heading(line).is_some()
        || fence(line).is_some()
        || is_rule(line)
        || is_quote(line)
        || list_marker(line).is_some_and(|marker| marker.number.is_none_or(|n| n == 1))
}

impl Renderer {
    fn blocks(&mut self, lines: &[&str], out: &mut String) {
        let mut i = 0;
        while i < lines.len() {
            let line = lines[i];
            if is_blank(line) {
                i += 1;
            } else if let Some((ticks, language)) = fence(line) {
                i = code_block(lines, i, ticks, language, out);
            } else if let Some((level, text)) = heading(line) {
                self.heading(level, text, out);
                i += 1;
            } else if is_rule(line) {
                out.push_str("<hr>\n");
                i += 1;
            } else if is_quote(line) {
                i = self.quote(lines, i, out);
            } else if let Some(marker) = list_marker(line) {
                i = self.list(lines, i, &marker, out);
            } else if line.contains('|') && lines.get(i + 1).is_some_and(|l| is_table_separator(l))
            {
                i = table(lines, i, out);
            } else if is_html_start(line) {
                while i < lines.len() && !is_blank(lines[i]) {
                    out.push_str(lines[i]);
                    out.push('\n');
                    i += 1;
                }
            } else {
                let start = i;
                i += 1;
                while i < lines.len() && !is_blank(lines[i]) && !interrupts_paragraph(lines[i]) {
                    i += 1;
                }
                let text: Vec<&str> = lines[start..i].iter().map(|l| l.trim()).collect();
                out.push_str("<p>");
                out.push_str(&inline(&text.join("\n")));
                out.push_str("</p>\n");
            }
        }
    }

    fn heading(&mut self, level: usize, text: &str, out: &mut String) {
        let html = inline(text);
        let slug = slugify(&html);
        let count = self.anchors.entry(slug.clone()).or_insert(0);
        *count += 1;
        let anchor = if *count == 1 {
            slug
        } else {
            format!("{slug}-{count}")
        };
        out.push_str(&format!("<h{level} id=\"{anchor}\">{html}</h{level}>\n"));
    }

    fn quote(&mut self, lines: &[&str], start: usize, out: &mut String) -> usize {
        let mut inner = Vec::new();
        let mut i = start;
        while i < lines.len() && is_quote(lines[i]) {
            let text = &lines[i].trim_start_matches(' ')[1..];
            inner.push(text.strip_prefix(' ').unwrap_or(text));
            i += 1;
        }
        out.push_str("<blockquote>\n");
        self.blocks(&inner, out);
        out.push_str("</blockquote>\n");
        i
    }

    fn list(&mut self, lines: &[&str], start: usize, first: &Marker, out: &mut String) -> usize {
        let ordered = first.number.is_some();
        let same_list = |line: &str| {
            list_marker(line)
                .filter(|m| m.indent <= first.indent + 1 && m.number.is_some() == ordered)
        };
        let mut items: Vec<Vec<&str>> = Vec::new();
        let mut content = first.content;
        let mut i = start;
        while i < lines.len() {
            let line = lines[i];
            if is_blank(line) {
                // Une ligne vide ne ferme la liste que si la suite n'en fait plus partie.
                let Some(next) = lines[i..].iter().find(|l| !is_blank(l)) else {
                    break;
                };
                if indent_of(next) >= first.indent + 2 {
                    items.last_mut().unwrap().push("");
                } else if same_list(next).is_none() {
                    break;
                }
                i += 1;
            } else if let Some(marker) = same_list(line) {
                content = marker.content;
                items.push(vec![&line[marker.content..]]);
                i += 1;
            } else if indent_of(line) >= first.indent + 2 {
                items
                    .last_mut()
                    .unwrap()
                    .push(&line[indent_of(line).min(content)..]);
                i += 1;
            } else {
                break;
            }
        }

        match first.number {
            Some(number) if number != 1 => out.push_str(&format!("<ol start=\"{number}\">\n")),
            Some(_) => out.push_str("<ol>\n"),
            None => out.push_str("<ul>\n"),
        }
        for item in &items {
            let mut body = String::new();
            self.blocks(item, &mut body);
            out.push_str("<li>");
            out.push_str(&tighten(&body));
            out.push_str("</li>\n");
        }
        out.push_str(if ordered { "</ol>\n" } else { "</ul>\n" });
        i
    }
}

/// Retire le `<p>` du premier paragraphe d'un élément de liste.
fn tighten(body: &str) -> String {
    let Some(rest) = body.strip_prefix("<p>") else {
        return body.to_string();
    };
    match rest.split_once("</p>\n") {
        Some((text, "")) => text.to_string(),
        Some((text, following)) => format!("{text}\n{following}"),
        None => body.to_string(),
    }
}

fn code_block(
    lines: &[&str],
    start: usize,
    ticks: usize,
    language: &str,
    out: &mut String,
) -> usize {
    out.push_str("<pre><code");
    if let Some(name) = language.split_whitespace().next() {
        out.push_str(&format!(" class=\"language-{}\"", escape_attribute(name)));
    }
    out.push('>');
    let mut i = start + 1;
    while i < lines.len() {
        let closes = fence(lines[i]).is_some_and(|(n, rest)| n >= ticks && rest.is_empty());
        if closes {
            i += 1;
            break;
        }
        for c in lines[i].chars() {
            push_text(out, c);
        }
        out.push('\n');
        i += 1;
    }
    out.push_str("</code></pre>\n");
    i
}

fn table(lines: &[&str], start: usize, out: &mut String) -> usize {
    let row = |line: &str, cell: &str| {
        let cells: String = table_cells(line)
            .iter()
            .map(|text| format!("<{cell}>{}</{cell}>", inline(text)))
            .collect();
        format!("<tr>{cells}</tr>\n")
    };
    out.push_str("<table>\n<thead>\n");
    out.push_str(&row(lines[start], "th"));
    out.push_str("</thead>\n<tbody>\n");
    let mut i = start + 2;
    while i < lines.len() && !is_blank(lines[i]) && lines[i].contains('|') {
        out.push_str(&row(lines[i], "td"));
        i += 1;
    }
    out.push_str("</tbody>\n</table>\n");
    i
}

/// Ancre d'un titre : lettres et chiffres en minuscules, séparés par des tirets.
fn slugify(html: &str) -> String {
    let mut slug = String::new();
    // Balises et entités (`&amp;`) séparent les mots sans en faire partie.
    let (mut in_tag, mut in_entity) = (false, false);
    for c in html.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if in_tag => {}
            '&' => in_entity = true,
            ';' if in_entity => in_entity = false,
            _ if in_entity && (c.is_ascii_alphanumeric() || c == '#') => {}
            _ if c.is_alphanumeric() => {
                in_entity = false;
                slug.extend(c.to_lowercase());
            }
            _ => in_entity = false,
        }
        if !c.is_alphanumeric() && !slug.ends_with('-') && !slug.is_empty() {
            slug.push('-');
        }
    }
    let slug = slug.trim_end_matches('-');
    if slug.is_empty() {
        "section".to_string()
    } else {
        slug.to_string()
    }
}

fn push_text(out: &mut String, c: char) {
    match c {
        '<' => out.push_str("&lt;"),
        '>' => out.push_str("&gt;"),
        '&' => out.push_str("&amp;"),
        _ => out.push(c),
    }
}

fn escape_attribute(value: &str) -> String {
    let mut out = String::new();
    for c in value.chars() {
        match c {
            '"' => out.push_str("&quot;"),
            _ => push_text(&mut out, c),
        }
    }
    out
}

/// Cible de `<https://…>` si le texte commence par un lien automatique.
fn autolink_target(text: &str) -> Option<&str> {
    let end = text.find('>')?;
    let target = &text[1..end];
    (["http://", "https://", "mailto:"]
        .iter()
        .any(|scheme| target.starts_with(scheme))
        && !target.contains(char::is_whitespace))
    .then_some(target)
}

fn inline(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    inline_into(&chars, &mut out);
    out
}

fn run_length(chars: &[char], at: usize, mark: char) -> usize {
    chars[at..].iter().take_while(|&&c| c == mark).count()
}

/// Position de la suite de `ticks` accents graves qui ferme un code en ligne.
fn code_span_end(chars: &[char], from: usize, ticks: usize) -> Option<usize> {
    let mut i = from;
    while i < chars.len() {
        if chars[i] == '`' {
            let run = run_length(chars, i, '`');
            if run == ticks {
                return Some(i);
            }
            i += run;
        } else {
            i += 1;
        }
    }
    None
}

/// Position du délimiteur fermant d'une emphase ouverte juste avant `start`.
fn emphasis_end(chars: &[char], start: usize, mark: char, width: usize) -> Option<usize> {
    let mut i = start;
    while i < chars.len() {
        match chars[i] {
            '\\' => i += 2,
            '`' => {
                let ticks = run_length(chars, i, '`');
                i = code_span_end(chars, i + ticks, ticks).unwrap_or(i) + ticks;
            }
            c if c == mark => {
                let run = run_length(chars, i, mark);
                // Dans une suite plus longue, ce sont les derniers signes qui ferment.
                let fits = if width == 2 { run >= 2 } else { run % 2 == 1 };
                let after = chars.get(i + run);
                let closes = fits
                    && i > start
                    && !chars[i - 1].is_whitespace()
                    && (mark == '*' || !after.is_some_and(|c| c.is_alphanumeric()));
                if closes {
                    return Some(i + run - width);
                }
                i += run;
            }
            _ => i += 1,
        }
    }
    None
}

/// Lien `[texte](cible "titre")` commençant à `open` : fin du texte, cible,
/// titre et position suivante.
fn link_at(chars: &[char], open: usize) -> Option<(usize, String, Option<String>, usize)> {
    let mut depth = 0;
    let mut i = open;
    let label_end = loop {
        match chars.get(i)? {
            '\\' => i += 1,
            '[' => depth += 1,
            ']' => {
                depth -= 1;
                if depth == 0 {
                    break i;
                }
            }
            _ => {}
        }
        i += 1;
    };
    if chars.get(label_end + 1) != Some(&'(') {
        return None;
    }
    let mut depth = 0;
    let mut quoted = false;
    let mut i = label_end + 1;
    let close = loop {
        match chars.get(i)? {
            '"' => quoted = !quoted,
            '(' if !quoted => depth += 1,
            ')' if !quoted => {
                depth -= 1;
                if depth == 0 {
                    break i;
                }
            }
            _ => {}
        }
        i += 1;
    };
    let inside: String = chars[label_end + 2..close].iter().collect();
    let inside = inside.trim();
    let (target, title) = match inside.strip_suffix('"').and_then(|s| s.split_once(" \"")) {
        Some((target, title)) => (target.trim(), Some(title.to_string())),
        None => (inside, None),
    };
    Some((label_end, target.to_string(), title, close + 1))
}

/// `&nom;`, `&#123;` ou `&#x1F;` commençant à `at`.
fn is_entity(chars: &[char], at: usize) -> bool {
    let rest = &chars[at + 1..];
    let name = rest.iter().take_while(|c| **c != ';').count();
    if name == 0 || name > 32 || rest.get(name) != Some(&';') {
        return false;
    }
    match rest[..name] {
        ['#', 'x' | 'X', ref hex @ ..] => {
            !hex.is_empty() && hex.iter().all(char::is_ascii_hexdigit)
        }
        ['#', ref digits @ ..] => !digits.is_empty() && digits.iter().all(char::is_ascii_digit),
        ref letters => letters.iter().all(char::is_ascii_alphanumeric),
    }
}

fn inline_into(chars: &[char], out: &mut String) {
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        match c {
            '\\' if chars.get(i + 1).is_some_and(char::is_ascii_punctuation) => {
                push_text(out, chars[i + 1]);
                i += 2;
            }
            '`' => {
                let ticks = run_length(chars, i, '`');
                match code_span_end(chars, i + ticks, ticks) {
                    Some(end) => {
                        let mut code = &chars[i + ticks..end];
                        let padded = code.len() >= 2
                            && code[0] == ' '
                            && code[code.len() - 1] == ' '
                            && code.iter().any(|c| *c != ' ');
                        if padded {
                            code = &code[1..code.len() - 1];
                        }
                        out.push_str("<code>");
                        code.iter().for_each(|&c| push_text(out, c));
                        out.push_str("</code>");
                        i = end + ticks;
                    }
                    None => {
                        out.extend(std::iter::repeat_n('`', ticks));
                        i += ticks;
                    }
                }
            }
            '!' if chars.get(i + 1) == Some(&'[') => match link_at(chars, i + 1) {
                Some((label_end, target, title, next)) => {
                    let alt: String = chars[i + 2..label_end].iter().collect();
                    out.push_str(&format!(
                        "<img src=\"{}\" alt=\"{}\"",
                        escape_attribute(&target),
                        escape_attribute(&alt)
                    ));
                    if let Some(title) = title {
                        out.push_str(&format!(" title=\"{}\"", escape_attribute(&title)));
                    }
                    out.push('>');
                    i = next;
                }
                None => {
                    out.push('!');
                    i += 1;
                }
            },
            '[' => match link_at(chars, i) {
                Some((label_end, target, title, next)) => {
                    out.push_str(&format!("<a href=\"{}\"", escape_attribute(&target)));
                    if let Some(title) = title {
                        out.push_str(&format!(" title=\"{}\"", escape_attribute(&title)));
                    }
                    out.push('>');
                    inline_into(&chars[i + 1..label_end], out);
                    out.push_str("</a>");
                    i = next;
                }
                None => {
                    out.push('[');
                    i += 1;
                }
            },
            '<' => {
                let rest: String = chars[i..].iter().collect();
                let is_tag = chars
                    .get(i + 1)
                    .is_some_and(|c| c.is_ascii_alphabetic() || *c == '/' || *c == '!');
                match (is_tag, rest.find('>')) {
                    (true, Some(end)) => {
                        if let Some(target) = autolink_target(&rest) {
                            let href = escape_attribute(target);
                            out.push_str(&format!("<a href=\"{href}\">{href}</a>"));
                        } else {
                            out.push_str(&rest[..=end]);
                        }
                        i += rest[..=end].chars().count();
                    }
                    _ => {
                        out.push_str("&lt;");
                        i += 1;
                    }
                }
            }
            '&' if is_entity(chars, i) => {
                out.push('&');
                i += 1;
            }
            '*' | '_' => {
                let run = run_length(chars, i, c);
                let inside_word = c == '_' && i > 0 && chars[i - 1].is_alphanumeric();
                let opens = |at: usize| {
                    !inside_word && chars.get(at).is_some_and(|next| !next.is_whitespace())
                };
                let strong = (run >= 2 && opens(i + 2))
                    .then(|| emphasis_end(chars, i + 2, c, 2))
                    .flatten();
                let emphasis = opens(i + 1)
                    .then(|| emphasis_end(chars, i + 1, c, 1))
                    .flatten();
                if let Some(end) = strong {
                    out.push_str("<strong>");
                    inline_into(&chars[i + 2..end], out);
                    out.push_str("</strong>");
                    i = end + 2;
                } else if let Some(end) = emphasis {
                    out.push_str("<em>");
                    inline_into(&chars[i + 1..end], out);
                    out.push_str("</em>");
                    i = end + 1;
                } else {
                    out.extend(std::iter::repeat_n(c, run));
                    i += run;
                }
            }
            _ => {
                push_text(out, c);
                i += 1;
            }
        }
    }
}
