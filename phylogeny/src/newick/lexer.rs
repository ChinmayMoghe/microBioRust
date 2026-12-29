use std::io::{Error, ErrorKind, Result};

#[derive(Debug, PartialEq)]
struct Span {
    end: usize,
    start: usize,
}

#[derive(Debug, PartialEq)]
enum TokenKind {
    Colon,
    Comma,
    ParenClose,
    ParenOpen,
    QuotedText,
    Semicolon,
    Text,
}

#[derive(Debug, PartialEq)]
struct Token {
    kind: TokenKind,
    span: Span,
}

struct Lexer<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }
}

impl<'a> Iterator for Lexer<'a> {
    type Item = Result<Token>;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            match self.buf.get(self.pos) {
                Some(b' ') | Some(b'\t') | Some(b'\r') | Some(b'\n') => self.pos += 1,
                Some(b'(') => {
                    let start = self.pos;
                    self.pos += 1;
                    return Some(Ok(Token {
                        kind: TokenKind::ParenOpen,
                        span: Span {
                            start,
                            end: self.pos,
                        },
                    }));
                }
                Some(b')') => {
                    let start = self.pos;
                    self.pos += 1;
                    return Some(Ok(Token {
                        kind: TokenKind::ParenClose,
                        span: Span {
                            start,
                            end: self.pos,
                        },
                    }));
                }
                Some(b'[') => {
                    if let Some(offset) = self.buf[self.pos..].iter().position(|&b| b == b']') {
                        self.pos += offset + 1;
                        continue;
                    } else {
                        return Some(Err(Error::new(
                            ErrorKind::InvalidInput,
                            "Failed to find closing bracket",
                        )));
                    }
                }
                Some(b'\'') => {
                    self.pos += 1;
                    let start = self.pos;
                    while let Some(b) = self.buf.get(self.pos) {
                        match b {
                            b'\'' => {
                                if let Some(&next) = self.buf.get(self.pos + 1) {
                                    if next == b'\'' {
                                        self.pos += 2;
                                        continue;
                                    } else {
                                        let end = self.pos;
                                        self.pos += 1;
                                        return Some(Ok(Token {
                                            kind: TokenKind::QuotedText,
                                            span: Span { start, end },
                                        }));
                                    }
                                } else {
                                    let end = self.pos;
                                    self.pos += 1;
                                    return Some(Ok(Token {
                                        kind: TokenKind::QuotedText,
                                        span: Span { start, end },
                                    }));
                                }
                            }
                            _ => {
                                self.pos += 1;
                            }
                        }
                    }
                    return Some(Err(Error::new(
                        ErrorKind::InvalidData,
                        "Cannot find closing quote please check the quoted label",
                    )));
                }
                Some(b':') => {
                    let start = self.pos;
                    self.pos += 1;
                    return Some(Ok(Token {
                        kind: TokenKind::Colon,
                        span: Span {
                            start,
                            end: self.pos,
                        },
                    }));
                }
                Some(b';') => {
                    let start = self.pos;
                    self.pos += 1;
                    return Some(Ok(Token {
                        kind: TokenKind::Semicolon,
                        span: Span {
                            start,
                            end: self.pos,
                        },
                    }));
                }
                Some(b',') => {
                    let start = self.pos;
                    self.pos += 1;
                    return Some(Ok(Token {
                        kind: TokenKind::Comma,
                        span: Span {
                            start,
                            end: self.pos,
                        },
                    }));
                }
                Some(_) => {
                    let start = self.pos;
                    self.pos += 1;
                    while let Some(&next) = self.buf.get(self.pos) {
                        if next.is_ascii_whitespace()
                            || matches!(next, b'(' | b')' | b'[' | b']' | b':' | b';' | b'|')
                        {
                            break;
                        }
                        self.pos += 1;
                    }

                    return Some(Ok(Token {
                        kind: TokenKind::Text,
                        span: Span {
                            start,
                            end: self.pos,
                        },
                    }));
                }
                None => return None,
            }
        }
    }
}

#[cfg(test)]
mod lexer_tests {
    use super::*;

    #[test]
    fn test_single_node() {
        let input = b"A".to_vec();
        let lexer = Lexer::new(&input);
        let tokens: Result<Vec<Token>> = lexer.collect();
        let result = tokens.unwrap();
        assert_eq!(
            result,
            vec![Token {
                kind: TokenKind::Text,
                span: Span { start: 0, end: 1 }
            }]
        )
    }

    #[test]
    fn test_single_root_with_label() {
        let input = b"()A".to_vec();
        let lexer = Lexer::new(&input);
        let tokens: Result<Vec<Token>> = lexer.collect();
        let result = tokens.unwrap();
        assert_eq!(
            result,
            vec![
                Token {
                    kind: TokenKind::ParenOpen,
                    span: Span { start: 0, end: 1 }
                },
                Token {
                    kind: TokenKind::ParenClose,
                    span: Span { start: 1, end: 2 }
                },
                Token {
                    kind: TokenKind::Text,
                    span: Span { start: 2, end: 3 }
                },
            ]
        )
    }

    #[test]
    fn test_paren_open() {
        let input = b"(".to_vec();
        let lexer = Lexer::new(&input);
        let tokens: Result<Vec<Token>> = lexer.collect();
        let result = tokens.unwrap();
        assert_eq!(
            result,
            vec![Token {
                kind: TokenKind::ParenOpen,
                span: Span { start: 0, end: 1 }
            },]
        )
    }

    #[test]
    fn test_paren_close() {
        let input = b"(".to_vec();
        let lexer = Lexer::new(&input);
        let tokens: Result<Vec<Token>> = lexer.collect();
        let result = tokens.unwrap();
        assert_eq!(
            result,
            vec![Token {
                kind: TokenKind::ParenOpen,
                span: Span { start: 0, end: 1 }
            },]
        )
    }

    #[test]
    fn test_empty_children() {
        let input = b"((),())".to_vec();
        let lexer = Lexer::new(&input);
        let tokens: Result<Vec<Token>> = lexer.collect();
        let result = tokens.unwrap();
        assert_eq!(
            result,
            vec![
                Token {
                    kind: TokenKind::ParenOpen,
                    span: Span { start: 0, end: 1 }
                },
                Token {
                    kind: TokenKind::ParenOpen,
                    span: Span { start: 1, end: 2 }
                },
                Token {
                    kind: TokenKind::ParenClose,
                    span: Span { start: 2, end: 3 }
                },
                Token {
                    kind: TokenKind::Comma,
                    span: Span { start: 3, end: 4 }
                },
                Token {
                    kind: TokenKind::ParenOpen,
                    span: Span { start: 4, end: 5 }
                },
                Token {
                    kind: TokenKind::ParenClose,
                    span: Span { start: 5, end: 6 }
                },
                Token {
                    kind: TokenKind::ParenClose,
                    span: Span { start: 6, end: 7 }
                },
            ]
        )
    }

    #[test]
    fn test_quoted_label() {
        let input = b"'Homo sapiens'".to_vec();
        let lexer = Lexer::new(&input);
        let tokens: Result<Vec<Token>> = lexer.collect();
        let result = tokens.unwrap();
        assert_eq!(
            result,
            vec![Token {
                kind: TokenKind::QuotedText,
                span: Span { start: 1, end: 13 }
            }]
        )
    }

    #[test]
    fn test_escaped_characters_quoted_label() {
        let input = b"'Homo ''Sapiens'".to_vec();
        let lexer = Lexer::new(&input);
        let tokens: Result<Vec<Token>> = lexer.collect();
        let result = tokens.unwrap();
        assert_eq!(
            result,
            vec![Token {
                kind: TokenKind::QuotedText,
                span: Span { start: 1, end: 15 }
            }]
        );
    }

    #[test]
    fn test_comment_skip_logic() {
        let input = b"Homo ['Logical comment'] Sapiens".to_vec();
        let lexer = Lexer::new(&input);
        let tokens: Result<Vec<Token>> = lexer.collect();
        let result = tokens.unwrap();
        assert_eq!(
            result,
            vec![
                Token {
                    kind: TokenKind::Text,
                    span: Span { start: 0, end: 4 }
                },
                Token {
                    kind: TokenKind::Text,
                    span: Span { start: 25, end: 32 }
                },
            ]
        );
    }
}
