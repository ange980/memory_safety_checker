/// Minimal C tokeniser that produces a flat token stream.
/// We intentionally keep this simple: the analysers work on token
/// sequences and line/column metadata, not on a full parse tree.
use std::fmt;

// ─── Token kinds ────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenKind {
    // Literals
    Ident(String),
    IntLiteral(i64),
    StringLiteral(String),

    // Punctuation
    LParen,
    RParen,
    LBracket,
    RBracket,
    LBrace,
    RBrace,
    Semicolon,
    Comma,
    Arrow,   // ->
    Dot,     // .
    Star,    // *
    Amp,     // &
    Assign,  // =
    Plus,
    Minus,

    // Keywords
    KwIf,
    KwElse,
    KwWhile,
    KwFor,
    KwReturn,
    KwStruct,
    KwTypedef,

    // Catch-all for anything we do not need to inspect closely
    Other(char),

    // Synthetic: end of token stream
    Eof,
}

impl fmt::Display for TokenKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TokenKind::Ident(s) => write!(f, "{}", s),
            TokenKind::IntLiteral(n) => write!(f, "{}", n),
            _ => write!(f, "{:?}", self),
        }
    }
}

/// A token with source-location information attached.
#[derive(Debug, Clone)]
pub struct Token {
    pub kind: TokenKind,
    /// Zero-based line number in the original source.
    pub line: usize,
    /// Zero-based byte offset on that line.
    pub col: usize,
}

impl Token {
    fn new(kind: TokenKind, line: usize, col: usize) -> Self {
        Self { kind, line, col }
    }
}