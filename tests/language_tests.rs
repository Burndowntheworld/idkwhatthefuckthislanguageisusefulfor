use idkwhatthefuckthislanguageisusefulfor::ast::Statement;
use idkwhatthefuckthislanguageisusefulfor::lexer::Lexer;
use idkwhatthefuckthislanguageisusefulfor::parser::Parser;

#[test]
fn test_lexer_recognizes_print() {
    let mut lexer = Lexer::new(r#"print("Hello")"#);
    let tokens = lexer.tokenize().unwrap();

    assert_eq!(tokens.len(), 5);
}

#[test]
fn test_lexer_rejects_unknown_identifier() {
    let mut lexer = Lexer::new("hello");

    assert!(lexer.tokenize().is_err());
}

#[test]
fn test_lexer_rejects_unterminated_string() {
    let mut lexer = Lexer::new(r#"print("Hello)"#);

    assert!(lexer.tokenize().is_err());
}

#[test]
fn test_parser_creates_print_statement() {
    let mut lexer = Lexer::new(r#"print("Hello")"#);
    let tokens = lexer.tokenize().unwrap();

    let mut parser = Parser::new(tokens);
    let program = parser.parse().unwrap();

    assert_eq!(
        program.statements,
        vec![Statement::Print("Hello".to_string())]
    );
}

#[test]
fn test_parser_handles_multiple_statements() {
    let mut lexer = Lexer::new(
        r#"
        print("One")
        print("Two")
        print("Three")
        "#
    );

    let tokens = lexer.tokenize().unwrap();

    let mut parser = Parser::new(tokens);
    let program = parser.parse().unwrap();

    assert_eq!(program.statements.len(), 3);
}

#[test]
fn test_parser_rejects_missing_parenthesis() {
    let mut lexer = Lexer::new(r#"print("Hello""#);
    let tokens = lexer.tokenize().unwrap();

    let mut parser = Parser::new(tokens);

    assert!(parser.parse().is_err());
}