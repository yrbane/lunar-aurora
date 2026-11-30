//! Découpage du CSS en jetons, d'après CSS Syntax Level 3 (§4.3).
//!
//! Deux écarts volontaires avec la spécification :
//! - le découpage est sans perte : la concaténation des textes redonne la source ;
//! - les commentaires sont des jetons, pour que le minifieur reconnaisse `/*!`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    Ident,
    Function,
    AtKeyword,
    Hash,
    String,
    BadString,
    Url,
    BadUrl,
    Number,
    Percentage,
    Dimension,
    Whitespace,
    Comment,
    Cdo,
    Cdc,
    Colon,
    Semicolon,
    Comma,
    LeftSquare,
    RightSquare,
    LeftParen,
    RightParen,
    LeftBrace,
    RightBrace,
    Delim,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Token<'a> {
    pub kind: TokenKind,
    /// Tranche exacte de la source.
    pub text: &'a str,
    /// Ligne, à partir de 1.
    pub line: u32,
    /// Colonne en caractères, à partir de 1.
    pub column: u32,
}

/// Découpe `source` en jetons. Ne retourne jamais d'erreur : une entrée
/// invalide produit des jetons `BadString`, `BadUrl` ou `Delim`.
pub fn tokenize(source: &str) -> Vec<Token<'_>> {
    let mut lexer = Lexer {
        src: source,
        pos: 0,
    };
    let mut tokens = Vec::new();
    let (mut line, mut column) = (1u32, 1u32);
    while lexer.pos < source.len() {
        let start = lexer.pos;
        let kind = lexer.consume_token();
        let text = &source[start..lexer.pos];
        tokens.push(Token {
            kind,
            text,
            line,
            column,
        });
        for c in text.chars() {
            if c == '\n' {
                line += 1;
                column = 1;
            } else {
                column += 1;
            }
        }
    }
    tokens
}

fn is_whitespace(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\r' | '\x0c')
}

fn is_newline(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\x0c')
}

fn is_name_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_' || !c.is_ascii()
}

fn is_name(c: char) -> bool {
    is_name_start(c) || c.is_ascii_digit() || c == '-'
}

fn is_valid_escape(c0: Option<char>, c1: Option<char>) -> bool {
    c0 == Some('\\') && matches!(c1, Some(c) if !is_newline(c))
}

fn starts_ident(c0: Option<char>, c1: Option<char>, c2: Option<char>) -> bool {
    match c0 {
        Some('-') => {
            matches!(c1, Some(c) if is_name_start(c) || c == '-') || is_valid_escape(c1, c2)
        }
        Some('\\') => is_valid_escape(c0, c1),
        Some(c) => is_name_start(c),
        None => false,
    }
}

fn starts_number(c0: Option<char>, c1: Option<char>, c2: Option<char>) -> bool {
    let digit = |c: Option<char>| matches!(c, Some(c) if c.is_ascii_digit());
    match c0 {
        Some('+' | '-') => digit(c1) || (c1 == Some('.') && digit(c2)),
        Some('.') => digit(c1),
        _ => digit(c0),
    }
}

struct Lexer<'a> {
    src: &'a str,
    pos: usize,
}

impl Lexer<'_> {
    fn peek(&self, n: usize) -> Option<char> {
        self.src[self.pos..].chars().nth(n)
    }

    fn advance(&mut self) {
        if let Some(c) = self.peek(0) {
            self.pos += c.len_utf8();
        }
    }

    fn rest_starts_with(&self, prefix: &str) -> bool {
        self.src[self.pos..].starts_with(prefix)
    }

    /// Consomme un caractère d'espacement ; `\r\n` compte pour un seul.
    fn consume_one_whitespace(&mut self) {
        if self.rest_starts_with("\r\n") {
            self.pos += 2;
        } else {
            self.advance();
        }
    }

    fn skip_whitespace(&mut self) {
        while matches!(self.peek(0), Some(c) if is_whitespace(c)) {
            self.advance();
        }
    }

    fn ident_ahead(&self, offset: usize) -> bool {
        starts_ident(
            self.peek(offset),
            self.peek(offset + 1),
            self.peek(offset + 2),
        )
    }

    fn number_ahead(&self) -> bool {
        starts_number(self.peek(0), self.peek(1), self.peek(2))
    }

    /// Consomme un jeton ; l'appelant garantit qu'il reste au moins un caractère.
    fn consume_token(&mut self) -> TokenKind {
        let c = self.peek(0).expect("consume_token appelé en fin d'entrée");
        if self.rest_starts_with("/*") {
            self.pos = match self.src[self.pos + 2..].find("*/") {
                Some(end) => self.pos + 2 + end + 2,
                None => self.src.len(),
            };
            return TokenKind::Comment;
        }
        if is_whitespace(c) {
            self.skip_whitespace();
            return TokenKind::Whitespace;
        }
        match c {
            '"' | '\'' => self.consume_string(c),
            '#' => {
                let named = matches!(self.peek(1), Some(n) if is_name(n))
                    || is_valid_escape(self.peek(1), self.peek(2));
                self.advance();
                if named {
                    self.consume_name();
                    TokenKind::Hash
                } else {
                    TokenKind::Delim
                }
            }
            '(' => self.single(TokenKind::LeftParen),
            ')' => self.single(TokenKind::RightParen),
            '[' => self.single(TokenKind::LeftSquare),
            ']' => self.single(TokenKind::RightSquare),
            '{' => self.single(TokenKind::LeftBrace),
            '}' => self.single(TokenKind::RightBrace),
            ',' => self.single(TokenKind::Comma),
            ':' => self.single(TokenKind::Colon),
            ';' => self.single(TokenKind::Semicolon),
            '+' | '.' if self.number_ahead() => self.consume_numeric(),
            '-' if self.number_ahead() => self.consume_numeric(),
            '-' if self.rest_starts_with("-->") => {
                self.pos += 3;
                TokenKind::Cdc
            }
            '<' if self.rest_starts_with("<!--") => {
                self.pos += 4;
                TokenKind::Cdo
            }
            '@' if self.ident_ahead(1) => {
                self.advance();
                self.consume_name();
                TokenKind::AtKeyword
            }
            _ if c.is_ascii_digit() => self.consume_numeric(),
            _ if self.ident_ahead(0) => self.consume_ident_like(),
            _ => self.single(TokenKind::Delim),
        }
    }

    fn single(&mut self, kind: TokenKind) -> TokenKind {
        self.advance();
        kind
    }

    /// Consomme une séquence d'échappement, barre oblique inverse comprise.
    fn consume_escape(&mut self) {
        self.advance();
        if matches!(self.peek(0), Some(c) if c.is_ascii_hexdigit()) {
            let mut digits = 0;
            while digits < 6 && matches!(self.peek(0), Some(c) if c.is_ascii_hexdigit()) {
                self.advance();
                digits += 1;
            }
            if matches!(self.peek(0), Some(c) if is_whitespace(c)) {
                self.consume_one_whitespace();
            }
        } else {
            self.advance();
        }
    }

    fn consume_name(&mut self) {
        loop {
            match self.peek(0) {
                Some(c) if is_name(c) => self.advance(),
                c if is_valid_escape(c, self.peek(1)) => self.consume_escape(),
                _ => break,
            }
        }
    }

    fn consume_string(&mut self, quote: char) -> TokenKind {
        self.advance();
        loop {
            match self.peek(0) {
                None => return TokenKind::String,
                Some(c) if c == quote => {
                    self.advance();
                    return TokenKind::String;
                }
                Some(c) if is_newline(c) => return TokenKind::BadString,
                Some('\\') => match self.peek(1) {
                    None => self.advance(),
                    Some(c) if is_newline(c) => {
                        self.advance();
                        self.consume_one_whitespace();
                    }
                    Some(_) => self.consume_escape(),
                },
                Some(_) => self.advance(),
            }
        }
    }

    fn consume_digits(&mut self) {
        while matches!(self.peek(0), Some(c) if c.is_ascii_digit()) {
            self.advance();
        }
    }

    fn consume_numeric(&mut self) -> TokenKind {
        let digit = |c: Option<char>| matches!(c, Some(c) if c.is_ascii_digit());
        if matches!(self.peek(0), Some('+' | '-')) {
            self.advance();
        }
        self.consume_digits();
        if self.peek(0) == Some('.') && digit(self.peek(1)) {
            self.advance();
            self.consume_digits();
        }
        if matches!(self.peek(0), Some('e' | 'E')) {
            let signed = matches!(self.peek(1), Some('+' | '-')) && digit(self.peek(2));
            if digit(self.peek(1)) || signed {
                self.advance();
                if signed {
                    self.advance();
                }
                self.consume_digits();
            }
        }
        if self.ident_ahead(0) {
            self.consume_name();
            TokenKind::Dimension
        } else if self.peek(0) == Some('%') {
            self.advance();
            TokenKind::Percentage
        } else {
            TokenKind::Number
        }
    }

    fn consume_ident_like(&mut self) -> TokenKind {
        let start = self.pos;
        self.consume_name();
        if self.peek(0) != Some('(') {
            return TokenKind::Ident;
        }
        let is_url = self.src[start..self.pos].eq_ignore_ascii_case("url");
        self.advance();
        if !is_url {
            return TokenKind::Function;
        }
        // `url(` suivi d'une chaîne quotée est une fonction ordinaire.
        let after_paren = self.pos;
        self.skip_whitespace();
        if matches!(self.peek(0), Some('"' | '\'')) {
            self.pos = after_paren;
            return TokenKind::Function;
        }
        self.consume_url()
    }

    fn consume_url(&mut self) -> TokenKind {
        loop {
            match self.peek(0) {
                None => return TokenKind::Url,
                Some(')') => {
                    self.advance();
                    return TokenKind::Url;
                }
                Some(c) if is_whitespace(c) => {
                    self.skip_whitespace();
                    match self.peek(0) {
                        None => return TokenKind::Url,
                        Some(')') => {
                            self.advance();
                            return TokenKind::Url;
                        }
                        Some(_) => return self.consume_bad_url(),
                    }
                }
                Some('"' | '\'' | '(') => return self.consume_bad_url(),
                Some(c) if c.is_control() => return self.consume_bad_url(),
                Some('\\') => {
                    if is_valid_escape(Some('\\'), self.peek(1)) {
                        self.consume_escape();
                    } else {
                        return self.consume_bad_url();
                    }
                }
                Some(_) => self.advance(),
            }
        }
    }

    fn consume_bad_url(&mut self) -> TokenKind {
        loop {
            match self.peek(0) {
                None => break,
                Some(')') => {
                    self.advance();
                    break;
                }
                c if is_valid_escape(c, self.peek(1)) => self.consume_escape(),
                Some(_) => self.advance(),
            }
        }
        TokenKind::BadUrl
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(src: &str) -> Vec<TokenKind> {
        tokenize(src).iter().map(|t| t.kind).collect()
    }

    fn rebuilt(src: &str) -> String {
        tokenize(src).iter().map(|t| t.text).collect()
    }

    #[test]
    fn lossless_on_valid_css() {
        let src = "@layer a, b;\n.x > .y:hover { color: oklch(50% 0.1 20 / .5); margin: -1.5e3px }";
        assert_eq!(rebuilt(src), src);
    }

    #[test]
    fn classifies_basic_tokens() {
        use TokenKind::*;
        assert_eq!(
            kinds("a{b:1px 50% 2 #fff}"),
            [
                Ident, LeftBrace, Ident, Colon, Dimension, Whitespace, Percentage, Whitespace,
                Number, Whitespace, Hash, RightBrace
            ]
        );
    }

    #[test]
    fn at_keyword_function_and_delims() {
        use TokenKind::*;
        assert_eq!(
            kinds("@media calc(1 + 2) > &"),
            [
                AtKeyword, Whitespace, Function, Number, Whitespace, Delim, Whitespace, Number,
                RightParen, Whitespace, Delim, Whitespace, Delim
            ]
        );
    }

    #[test]
    fn strings_keep_escapes_and_quotes() {
        let t = tokenize(r#"a{content:"a\"b;}" 'c'}"#);
        assert_eq!(t[4].kind, TokenKind::String);
        assert_eq!(t[4].text, r#""a\"b;}""#);
    }

    #[test]
    fn unquoted_url_is_one_token_quoted_is_function() {
        assert_eq!(kinds("url(a/b.png)"), [TokenKind::Url]);
        assert_eq!(
            kinds("url('a b.png')"),
            [
                TokenKind::Function,
                TokenKind::String,
                TokenKind::RightParen
            ]
        );
        assert_eq!(kinds("url(data:image/svg+xml,%3Csvg%3E)"), [TokenKind::Url]);
    }

    #[test]
    fn comments_are_tokens() {
        let t = tokenize("/*! keep */a/* drop */");
        assert_eq!(t[0].kind, TokenKind::Comment);
        assert_eq!(t[0].text, "/*! keep */");
        assert_eq!(t[2].kind, TokenKind::Comment);
    }

    #[test]
    fn custom_property_and_negative_idents() {
        assert_eq!(
            kinds("--la-x -moz-y"),
            [TokenKind::Ident, TokenKind::Whitespace, TokenKind::Ident]
        );
    }

    #[test]
    fn numbers_signs_and_exponents() {
        use TokenKind::*;
        assert_eq!(
            kinds("-1.5e3px +.5 1e 2-3"),
            [
                Dimension, Whitespace, Number, Whitespace, Dimension, Whitespace, Number, Number
            ]
        );
    }

    #[test]
    fn positions_are_one_based() {
        let t = tokenize("a\n  b");
        assert_eq!((t[0].line, t[0].column), (1, 1));
        assert_eq!((t[2].line, t[2].column), (2, 3));
    }

    #[test]
    fn invalid_input_never_panics_and_stays_lossless() {
        for src in [
            "\"unterminated",
            "/* unterminated",
            "url(a b",
            "a{b:'x\ny'}",
            "\\",
            "é{→:1}",
            "",
        ] {
            assert_eq!(rebuilt(src), src);
        }
        assert_eq!(kinds("\"abc\n")[0], TokenKind::BadString);
    }

    #[test]
    fn cr_and_ff_are_newlines() {
        use TokenKind::*;
        // Suite de ligne échappée dans une chaîne, en CRLF.
        assert_eq!(kinds("\"x\\\r\n y\""), [String]);
        assert_eq!(kinds("\"abc\r")[0], BadString);
        assert_eq!(kinds("\"abc\x0c")[0], BadString);
        // L'espace qui termine un échappement hexadécimal peut être un CRLF.
        assert_eq!(kinds(".x\\41\r\nb"), [Delim, Ident]);
        // Une barre oblique inverse suivie d'un retour chariot n'est pas un échappement.
        assert_eq!(kinds("\\\r"), [Delim, Whitespace]);
    }
}
