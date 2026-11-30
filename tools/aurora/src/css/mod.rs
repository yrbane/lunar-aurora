//! Traitement du CSS : découpage en jetons, assemblage et minification.

pub mod tokenizer;

pub use tokenizer::{Token, TokenKind, tokenize};
