#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    // Keywords
    ClassDiagram,
    Class,
    // Symbols
    OpenBrace,      // {
    CloseBrace,     // }
    OpenParen,      // (
    CloseParen,     // )
    Plus,           // +
    Minus,          // -
    Hash,           // #
    Inheritance,    // <|--
    // Literals
    Identifier(String),
    // Control
    Eof, // End of File
}

pub fn tokenize(input: &str) -> Result<Vec<Token>, String> {
    let mut tokens = Vec::new();
    let mut chars = input.chars().peekable();

    while let Some(c) = chars.next() {
        match c {
            // Skip whitespace
            c if c.is_whitespace() => continue,
            '{' => tokens.push(Token::OpenBrace),
            '}' => tokens.push(Token::CloseBrace),
            '(' => tokens.push(Token::OpenParen),
            ')' => tokens.push(Token::CloseParen),
            '+' => tokens.push(Token::Plus),
            '-' => tokens.push(Token::Minus),
            '#' => tokens.push(Token::Hash),
            '<' => { // Check for '<|--'
                if chars.next() == Some('|') && chars.next() == Some('-') && chars.next() == Some('-') {
                    tokens.push(Token::Inheritance);
                } else {
                    return Err("Unexpected character: '<'. Did you mean '<|--'?".to_string());
                }
            }
            // Identifiers and Keywords
            c if c.is_alphabetic() => {
                let mut identifier = String::new();
                identifier.push(c);
                while let Some(&next_c) = chars.peek() {
                    if next_c.is_alphanumeric() || next_c == '_' {
                        identifier.push(chars.next().unwrap());
                    } else {
                        break;
                    }
                }
                match identifier.as_str() {
                    "classDiagram" => tokens.push(Token::ClassDiagram),
                    "class" => tokens.push(Token::Class),
                    _ => tokens.push(Token::Identifier(identifier)),
                }
            }
            _ => return Err(format!("Unexpected character: {}", c)),
        }
    }
    tokens.push(Token::Eof);
    Ok(tokens)
}