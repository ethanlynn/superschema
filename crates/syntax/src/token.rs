#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Token {
    /// A sentinel value representing the end of the file.
    Eof,
    /// A sequence of invalid characters.
    Invalid,
    /// A sequence of whitespace characters.
    Whitespace,
    /// `enum`
    KeywordEnum,
    /// `struct`
    KeywordStruct,
    /// An identifier for a type, parameter, variable, etc.
    Identifier,
    /// `(`
    LeftParen,
    /// `)`
    RightParen,
    /// `[`
    LeftBracket,
    /// `]`
    RightBracket,
    /// `{`
    LeftBrace,
    /// `}`
    RightBrace,
    /// `,`,
    Comma,
    /// `:`,
    Colon,
}

impl Token {
    pub fn lookup_keyword(keyword_or_identifier: &str) -> Self {
        match keyword_or_identifier {
            "enum" => Self::KeywordEnum,
            "struct" => Self::KeywordStruct,
            _ => Self::Identifier,
        }
    }
}
