use crate::{span::Span, token::Token};

const EOF_BYTE: u8 = b'\0';

pub struct Lexer<'source> {
    source: &'source str,
    span: Span,
    token: Token,
}

impl<'source> Lexer<'source> {
    pub fn new(source: &'source str) -> Self {
        Self {
            source,
            span: Span { start: 0, end: 0 },
            token: Token::Eof,
        }
    }

    pub fn span(self: &Self) -> Span {
        self.span
    }

    pub fn slice(self: &Self) -> &'source str {
        &self.source[self.span.start..self.span.end]
    }

    pub fn token(&self) -> Token {
        self.token
    }

    pub fn advance(self: &mut Self) {
        enum State {
            Start,
            Whitespace,
            Identifier,
        }
        let mut state = State::Start;
        self.span.start = self.span.end;
        self.token = loop {
            let peek = *self
                .source
                .as_bytes()
                .get(self.span.end)
                .unwrap_or(&EOF_BYTE);
            state = match state {
                State::Start => match peek {
                    c if c.is_ascii_whitespace() => {
                        self.span.end += 1;
                        State::Whitespace
                    }
                    c if c.is_ascii_alphabetic() || c == b'_' => {
                        self.span.end += 1;
                        State::Identifier
                    }
                    b'(' => {
                        self.span.end += 1;
                        break Token::LeftParen;
                    }
                    b')' => {
                        self.span.end += 1;
                        break Token::RightParen;
                    }
                    b'[' => {
                        self.span.end += 1;
                        break Token::LeftBracket;
                    }
                    b']' => {
                        self.span.end += 1;
                        break Token::RightBracket;
                    }
                    b'{' => {
                        self.span.end += 1;
                        break Token::LeftBrace;
                    }
                    b'}' => {
                        self.span.end += 1;
                        break Token::RightBrace;
                    }
                    b',' => {
                        self.span.end += 1;
                        break Token::Comma;
                    }
                    b':' => {
                        self.span.end += 1;
                        break Token::Colon;
                    }
                    b'\0' => break Token::Eof,
                    _ => {
                        self.span.end += 1;
                        break Token::Invalid;
                    }
                },
                State::Whitespace => match peek {
                    c if c.is_ascii_whitespace() => {
                        self.span.end += 1;
                        State::Whitespace
                    }
                    _ => break Token::Whitespace,
                },
                State::Identifier => match peek {
                    c if c.is_ascii_alphanumeric() || c == b'_' => {
                        self.span.end += 1;
                        State::Identifier
                    }
                    _ => break Token::lookup_keyword(self.slice()),
                },
            };
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    macro_rules! assert_token {
        ($source:expr, $expected_token:expr) => {
            let mut lexer = Lexer::new($source);
            lexer.advance();
            assert_eq!(lexer.token, $expected_token);
            assert_eq!(
                lexer.span,
                Span {
                    start: 0,
                    end: $source.len()
                }
            );
            lexer.advance();
            assert_eq!(lexer.token, Token::Eof);
            assert_eq!(
                lexer.span,
                Span {
                    start: $source.len(),
                    end: $source.len()
                }
            )
        };
    }

    #[test]
    fn test_whitespace() {
        assert_token!(" \t\r\n", Token::Whitespace);
    }

    #[test]
    fn test_keywords() {
        assert_token!("enum", Token::KeywordEnum);
        assert_token!("struct", Token::KeywordStruct);
    }

    #[test]
    fn test_identifiers() {
        assert_token!("_", Token::Identifier);
        assert_token!("foo1", Token::Identifier);
        assert_token!("lowerCamel", Token::Identifier);
        assert_token!("UpperCamel", Token::Identifier);
        assert_token!("lower_snake", Token::Identifier);
        assert_token!("UPPER_SNAKE", Token::Identifier);
    }

    #[test]
    fn test_punctuation() {
        assert_token!("(", Token::LeftParen);
        assert_token!(")", Token::RightParen);
        assert_token!("[", Token::LeftBracket);
        assert_token!("]", Token::RightBracket);
        assert_token!("{", Token::LeftBrace);
        assert_token!("}", Token::RightBrace);
        assert_token!(",", Token::Comma);
        assert_token!(":", Token::Colon);
    }

    #[test]
    fn test_invalid() {
        assert_token!("@", Token::Invalid);
    }
}
