#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    Print,
    LeftParen,
    RightParen,
    String(String),
    EOF,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub line: usize,
    pub column: usize,
}

pub struct Lexer {
    source: Vec<char>,
    position: usize,
    line: usize,
    column: usize,
}

impl Lexer {
    pub fn new(source: &str) -> Self {
        Self {
            source: source.chars().collect(),
            position: 0,
            line: 1,
            column: 1,
        }
    }

    fn peek(&self) -> Option<char> {
        self.source.get(self.position).copied()
    }

    fn advance(&mut self) -> Option<char> {
        let ch = self.peek()?;

        self.position += 1;

        if ch == '\n' {
            self.line += 1;
            self.column = 1;
        } else {
            self.column += 1;
        }

        Some(ch)
    }

    fn make_token(&self, kind: TokenKind, line: usize, column: usize) -> Token {
        Token { kind, line, column }
    }

    fn skip_whitespace(&mut self) {
        while let Some(ch) = self.peek() {
            if ch.is_whitespace() {
                self.advance();
            } else {
                break;
            }
        }
    }

    fn read_string(&mut self) -> Result<String, String> {
        let mut value = String::new();

        while let Some(ch) = self.advance() {
            match ch {
                '"' => return Ok(value),

                '\\' => {
                    let escaped = self.advance().ok_or_else(|| {
                        format!(
                            "Unterminated escape sequence at {}:{}",
                            self.line, self.column
                        )
                    })?;

                    match escaped {
                        'n' => value.push('\n'),
                        't' => value.push('\t'),
                        '"' => value.push('"'),
                        '\\' => value.push('\\'),

                        other => {
                            return Err(format!(
                                "Unknown escape sequence '\\{}' at {}:{}",
                                other, self.line, self.column
                            ));
                        }
                    }
                }

                other => value.push(other),
            }
        }

        Err(format!(
            "Unterminated string at {}:{}",
            self.line, self.column
        ))
    }

    pub fn tokenize(&mut self) -> Result<Vec<Token>, String> {
        let mut tokens = Vec::new();

        while let Some(ch) = self.peek() {
            if ch.is_whitespace() {
                self.skip_whitespace();
                continue;
            }

            let token_line = self.line;
            let token_column = self.column;

            match ch {
                '(' => {
                    self.advance();

                    tokens.push(self.make_token(
                        TokenKind::LeftParen,
                        token_line,
                        token_column,
                    ));
                }

                ')' => {
                    self.advance();

                    tokens.push(self.make_token(
                        TokenKind::RightParen,
                        token_line,
                        token_column,
                    ));
                }

                '"' => {
                    self.advance();

                    let value = self.read_string()?;

                    tokens.push(self.make_token(
                        TokenKind::String(value),
                        token_line,
                        token_column,
                    ));
                }

                'a'..='z' | 'A'..='Z' | '_' => {
                    let mut identifier = String::new();

                    while let Some(c) = self.peek() {
                        if c.is_alphanumeric() || c == '_' {
                            identifier.push(c);
                            self.advance();
                        } else {
                            break;
                        }
                    }

                    if identifier == "print" {
                        tokens.push(self.make_token(
                            TokenKind::Print,
                            token_line,
                            token_column,
                        ));
                    } else {
                        return Err(format!(
                            "Unknown identifier '{}' at {}:{}",
                            identifier, token_line, token_column
                        ));
                    }
                }

                _ => {
                    return Err(format!(
                        "Unexpected character '{}' at {}:{}",
                        ch, token_line, token_column
                    ));
                }
            }
        }

        tokens.push(self.make_token(
            TokenKind::EOF,
            self.line,
            self.column,
        ));

        Ok(tokens)
    }
}