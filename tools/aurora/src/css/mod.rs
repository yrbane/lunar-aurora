//! Traitement du CSS : découpage en jetons, assemblage et minification.

pub mod minifier;
pub mod tokenizer;

pub use minifier::minify;
pub use tokenizer::{Token, TokenKind, tokenize};
