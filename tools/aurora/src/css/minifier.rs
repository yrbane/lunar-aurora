//! Minification du CSS par jetons : on ne retire que ce qui est sans effet
//! (commentaires, espaces superflus, dernier point-virgule d'un bloc).
//! Aucune valeur n'est réécrite.

use super::tokenizer::{Token, TokenKind, tokenize};

/// Retourne `source` sans ses espaces et commentaires inutiles.
pub fn minify(source: &str) -> String {
    let tokens = tokenize(source);
    let mut out = String::with_capacity(source.len());
    // Dernier jeton significatif rencontré (ni espace ni commentaire).
    let mut prev: Option<Token> = None;
    let mut i = 0;
    while i < tokens.len() {
        let token = tokens[i];
        if is_trivia(token.kind) {
            i = emit_trivia_run(&tokens, i, prev, &mut out);
            continue;
        }
        if token.kind == TokenKind::Semicolon
            && next_significant(&tokens, i + 1)
                .is_some_and(|(_, t)| t.kind == TokenKind::RightBrace)
        {
            i += 1;
            continue;
        }
        out.push_str(token.text);
        prev = Some(token);
        i += 1;
        if let Some(colon) = custom_property_colon(&tokens, i - 1) {
            let end = custom_property_value_end(&tokens, colon + 1);
            let from = offset_of(source, tokens.get(colon + 1), source.len());
            let to = offset_of(source, tokens.get(end), source.len());
            out.push(':');
            out.push_str(source[from..to].trim_matches(is_css_whitespace));
            let value_end = tokens[colon + 1..end]
                .iter()
                .rev()
                .find(|t| !is_trivia(t.kind));
            if value_end.is_some_and(|t| t.kind == TokenKind::BadString) {
                out.push('\n');
            }
            prev = Some(tokens[end - 1]);
            i = end;
        }
    }
    out
}

/// Les espaces au sens de CSS ; l'espace insécable n'en fait pas partie.
fn is_css_whitespace(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\r' | '\x0c')
}

fn is_trivia(kind: TokenKind) -> bool {
    matches!(kind, TokenKind::Whitespace | TokenKind::Comment)
}

fn is_license_comment(token: &Token) -> bool {
    token.kind == TokenKind::Comment && token.text.starts_with("/*!")
}

fn is_delim(token: &Token, text: &str) -> bool {
    token.kind == TokenKind::Delim && token.text == text
}

fn next_significant<'a>(tokens: &[Token<'a>], from: usize) -> Option<(usize, Token<'a>)> {
    (from..tokens.len())
        .map(|i| (i, tokens[i]))
        .find(|(_, t)| !is_trivia(t.kind))
}

/// Position en octets du début de `token` dans `source`, ou `fallback` s'il n'existe pas.
fn offset_of(source: &str, token: Option<&Token>, fallback: usize) -> usize {
    token.map_or(fallback, |t| {
        t.text.as_ptr() as usize - source.as_ptr() as usize
    })
}

/// Un espace entre `prev` et `next` change-t-il le sens du CSS ?
fn space_matters(prev: Option<Token>, next: Option<Token>) -> bool {
    use TokenKind::*;
    let (Some(prev), Some(next)) = (prev, next) else {
        return false;
    };
    let boundary = |t: &Token| {
        matches!(t.kind, LeftBrace | RightBrace | Semicolon | Comma)
            || is_delim(t, ">")
            || is_delim(t, "~")
    };
    if boundary(&prev) || boundary(&next) {
        return false;
    }
    if matches!(prev.kind, Colon | LeftParen | LeftSquare | Function) {
        return false;
    }
    !(matches!(next.kind, RightParen | RightSquare) || is_delim(&next, "!"))
}

/// Traite une suite d'espaces et de commentaires commençant en `start` ;
/// retourne l'indice du jeton significatif suivant.
fn emit_trivia_run(tokens: &[Token], start: usize, prev: Option<Token>, out: &mut String) -> usize {
    let end = next_significant(tokens, start).map_or(tokens.len(), |(i, _)| i);
    let run = &tokens[start..end];
    if prev.is_some_and(|t| t.kind == TokenKind::BadString) {
        // Seul un saut de ligne termine une chaîne non fermée : le retirer
        // lui ferait avaler toute la suite.
        out.push('\n');
        for token in run.iter().filter(|t| is_license_comment(t)) {
            out.push_str(token.text);
        }
        return end;
    }
    let needed = space_matters(prev, tokens.get(end).copied());
    let has_space = run.iter().any(|t| t.kind == TokenKind::Whitespace);
    let has_license = run.iter().any(is_license_comment);
    if needed && has_space {
        out.push(' ');
    } else if needed && !has_license {
        // Un commentaire seul séparait deux jetons : un commentaire vide les garde distincts.
        out.push_str("/**/");
    }
    for token in run.iter().filter(|t| is_license_comment(t)) {
        out.push_str(token.text);
    }
    end
}

/// Si le jeton `index` est le nom d'une déclaration de propriété personnalisée,
/// retourne l'indice de son `:`.
fn custom_property_colon(tokens: &[Token], index: usize) -> Option<usize> {
    use TokenKind::*;
    let name = tokens[index];
    if name.kind != Ident || !name.text.starts_with("--") {
        return None;
    }
    let before = tokens[..index].iter().rev().find(|t| !is_trivia(t.kind));
    if !before.is_none_or(|t| matches!(t.kind, LeftBrace | RightBrace | Semicolon)) {
        return None;
    }
    next_significant(tokens, index + 1)
        .filter(|(_, t)| t.kind == Colon)
        .map(|(i, _)| i)
}

/// Indice du jeton qui termine la valeur commençant en `from` : le `;` ou le `}`
/// de même profondeur, ou la fin de l'entrée.
fn custom_property_value_end(tokens: &[Token], from: usize) -> usize {
    use TokenKind::*;
    let mut depth = 0usize;
    for (i, token) in tokens.iter().enumerate().skip(from) {
        match token.kind {
            LeftParen | LeftSquare | LeftBrace | Function => depth += 1,
            RightParen | RightSquare | RightBrace if depth > 0 => depth -= 1,
            RightBrace | Semicolon if depth == 0 => return i,
            _ => {}
        }
    }
    tokens.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_whitespace_and_comments() {
        assert_eq!(
            minify("/* c */ a , b {\n  color : red ;\n  margin: 0 auto;\n}\n"),
            "a,b{color :red;margin:0 auto}"
        );
    }

    #[test]
    fn keeps_license_comments() {
        assert_eq!(minify("/*! MIT */\na{}"), "/*! MIT */a{}");
    }

    #[test]
    fn keeps_significant_whitespace() {
        assert_eq!(minify("a :hover{}"), "a :hover{}");
        assert_eq!(minify("a * b{}"), "a * b{}");
        assert_eq!(
            minify("a{width:calc( 1px + 2px * 3 )}"),
            "a{width:calc(1px + 2px * 3)}"
        );
        assert_eq!(
            minify("@media screen and (min-width: 1px) {a{}}"),
            "@media screen and (min-width:1px){a{}}"
        );
        assert_eq!(minify("a{margin:-1px -2px}"), "a{margin:-1px -2px}");
    }

    #[test]
    fn compacts_combinators_and_important() {
        assert_eq!(
            minify("a > b ~ c { color: red !important }"),
            "a>b~c{color:red!important}"
        );
    }

    #[test]
    fn nesting_and_layers_survive() {
        assert_eq!(
            minify("@layer x {\n .a {\n  & .b { c: d; }\n  &:hover { e: f }\n }\n}"),
            "@layer x{.a{& .b{c:d}&:hover{e:f}}}"
        );
    }

    #[test]
    fn strings_and_urls_untouched() {
        assert_eq!(
            minify("a{content:\"  /* x */  \";background:url( 'a b.png' )}"),
            "a{content:\"  /* x */  \";background:url('a b.png')}"
        );
        let data = "a{b:url(\"data:image/svg+xml,%3Csvg viewBox='0 0 1 1'%3E  %3C/svg%3E\")}";
        assert_eq!(minify(data), data);
    }

    #[test]
    fn custom_property_values_kept_verbatim() {
        assert_eq!(
            minify(":root {\n  --a:  1px  +  2px ;\n  --b: { x : y } ;\n  --c: /* k */ red;\n}"),
            ":root{--a:1px  +  2px;--b:{ x : y };--c:/* k */ red}"
        );
    }

    #[test]
    fn custom_property_references_are_not_declarations() {
        assert_eq!(
            minify("a { color : var( --x , red ) }"),
            "a{color :var(--x,red)}"
        );
        assert_eq!(
            minify("@property --x { syntax : '<length>' ; }"),
            "@property --x{syntax :'<length>'}"
        );
    }

    #[test]
    fn dropped_comment_never_glues_two_tokens() {
        assert_eq!(minify("a/* c */b{}"), "a/**/b{}");
        assert_eq!(minify("a{b:c/* c */;}"), "a{b:c}");
    }

    #[test]
    fn license_comment_keeps_surrounding_combinator() {
        assert_eq!(minify("a /*! x */ b{}"), "a /*! x */b{}");
    }

    #[test]
    fn idempotent() {
        for src in [
            ".a { b : c ; --d:  e  f ; } /*! l */ @media (x) { g > h { i: calc(1 + 2) } }",
            "a/* c */b{} a /*! x */ b{}",
        ] {
            let once = minify(src);
            assert_eq!(minify(&once), once);
        }
    }

    #[test]
    fn truncated_input_does_not_panic() {
        for src in [
            "a{b:c",
            "a{--x: (",
            "/* open",
            "a{b:\"open",
            "--x:",
            "a{--x",
        ] {
            let _ = minify(src);
        }
    }

    #[test]
    fn newline_after_unterminated_string_is_kept() {
        // Sans ce saut de ligne, la chaîne avalerait toute la suite du fichier.
        assert_eq!(minify("a{b:\"x\n}c{d:e}"), "a{b:\"x\n}c{d:e}");
        assert_eq!(minify("a{b:'x\r\n  ;c:d}"), "a{b:'x\n;c:d}");
    }

    #[test]
    fn custom_property_value_keeps_non_css_whitespace() {
        // L'espace insécable est un caractère de nom en CSS, pas un espace.
        assert_eq!(
            minify("a{--x: \u{a0}foo\u{a0} ;}"),
            "a{--x:\u{a0}foo\u{a0}}"
        );
    }
}
