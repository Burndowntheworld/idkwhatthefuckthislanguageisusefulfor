use crate::ast::{Program, Statement};
use crate::lexer::{Token, TokenKind};

pub struct Parser {
    tokens: Vec<Token>,
    position: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            position: 0,
        }
    }

    fn peek(&self) -> &Token {
        &self.tokens[self.position]
    }

    fn advance(&mut self) -> Token {
        let token = self.tokens[self.position].clone();

        if !matches!(token.kind, TokenKind::EOF) {
            self.position += 1;
        }

        token
    }

    fn consume(&mut self, expected: TokenKind) -> Result<(), String> {
        let token = self.peek();

        if std::mem::discriminant(&token.kind)
            == std::mem::discriminant(&expected)
        {
            self.advance();
            Ok(())
        } else {
            Err(format!(
                "Expected {:?}, found {:?} at {}:{}",
                expected,
                token.kind,
                token.line,
                token.column
            ))
        }
    }

    fn parse_statement(&mut self) -> Result<Statement, String> {
        self.consume(TokenKind::Print)?;
        self.consume(TokenKind::LeftParen)?;

        let token = self.advance();

        let value = match token.kind {
            TokenKind::String(value) => value,

            other => {
                return Err(format!(
                    "Expected a string, found {:?} at {}:{}",
                    other,
                    token.line,
                    token.column
                ));
            }
        };

        self.consume(TokenKind::RightParen)?;

        Ok(Statement::Print(value))
    }

    pub fn parse(&mut self) -> Result<Program, String> {
        let mut statements = Vec::new();

        while !matches!(self.peek().kind, TokenKind::EOF) {
            statements.push(self.parse_statement()?);
        }

        Ok(Program { statements })
    }
}