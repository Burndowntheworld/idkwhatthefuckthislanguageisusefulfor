use crate::ast::{Program, Statement};
use base64::{engine::general_purpose::STANDARD, Engine};

pub struct Interpreter;

impl Interpreter {
    pub fn new() -> Self {
        Self
    }

    pub fn execute(&self, program: &Program) {
        for statement in &program.statements {
            match statement {
                Statement::Print(value) => {
                    let encoded = STANDARD.encode(value);
                    println!("{}", encoded);
                }
            }
        }
    }
}