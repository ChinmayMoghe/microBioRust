use std::io::{Error, ErrorKind, Result};

struct Span {
    end: usize,
    start: usize,
}

enum TokenKind {
    Colon,
    Comma,
    ParenClose,
    ParenOpen,
    QuotedText,
    Semicolon,
    Text,
}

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

    fn skip_whitespace(&mut self) {
        let skipped = self.buf[self.pos..]
            .iter()
            .take_while(|b| b.is_ascii_whitespace())
            .count();
        self.pos += skipped;
    }
}

impl<'a> Iterator for Lexer<'a> {
    type Item = Result<Token>;

    fn next(&mut self) -> Option<Self::Item> {
        self.skip_whitespace();
        loop {
            match self.buf.get(self.pos) {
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
                    if let Some(offset) = self.buf[self.pos..].iter().position(|&b| b == b'[') {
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
                    let start = self.pos;
                    self.pos = start + 1;
                    while let Some(b) = self.buf.get(self.pos) {
                        match b {
                            b'\'' => {
                                if let Some(&next) = self.buf.get(self.pos + 1) {
                                    if next == b'\'' {
                                        self.pos += 2;
                                        continue;
                                    } else {
                                        self.pos += 1;
                                        return Some(Ok(Token {
                                            kind: TokenKind::QuotedText,
                                            span: Span {
                                                start,
                                                end: self.pos,
                                            },
                                        }));
                                    }
                                } else {
                                    self.pos += 1;
                                    return Some(Ok(Token {
                                        kind: TokenKind::QuotedText,
                                        span: Span {
                                            start,
                                            end: self.pos,
                                        },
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
                    while let Some(&next) = self.buf.get(self.pos) {
                        if next.is_ascii_whitespace()
                            || matches!(next, b'(' | b')' | b'[' | b']' | b':' | b';' | b'|')
                        {
                            break;
                        }
                        self.pos += 1;
                    }

                    self.pos += 1;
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
