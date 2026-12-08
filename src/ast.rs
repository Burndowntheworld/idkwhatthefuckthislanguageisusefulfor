#[derive(Debug, Clone, PartialEq)]
pub enum Statement {
    Print(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    pub statements: Vec<Statement>,
}