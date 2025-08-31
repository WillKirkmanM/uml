use crate::{ast::{Class, ClassDiagram, Field, Method, Relationship, RelationshipType, Visibility}, lexer::{tokenize, Token}};

pub struct Parser {
    tokens: Vec<Token>,
    position: usize,
}

pub fn parse_uml(input: &str) -> Result<ClassDiagram, String> {
    let tokens = tokenize(input)?;
    let mut parser = Parser::new(tokens);
    parser.parse_diagram()
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Parser { tokens, position: 0 }
    }

    /// Look at the current token without consuming it.
    fn peek(&self) -> &Token {
        &self.tokens[self.position]
    }
    
    /// Look at the next token after the current one.
    fn peek_next(&self) -> &Token {
        &self.tokens[self.position + 1]
    }

    /// Consume the current token and advance to the next one.
    fn consume(&mut self) -> &Token {
        self.position += 1;
        &self.tokens[self.position - 1]
    }

    /// Consume a token if it's an identifier, otherwise return an error.
    fn expect_identifier(&mut self) -> Result<String, String> {
        match self.consume() {
            Token::Identifier(name) => Ok(name.clone()),
            other => Err(format!("Expected an identifier, but found {:?}", other)),
        }
    }

    /// The main entry point for parsing.
    pub fn parse_diagram(&mut self) -> Result<ClassDiagram, String> {
        let mut diagram = ClassDiagram::default();

        if self.consume() != &Token::ClassDiagram {
            return Err("Expected 'classDiagram' keyword".to_string());
        }

        // Parse class definitions
        while let Token::Class = self.peek() {
            let class = self.parse_class()?;
            diagram.classes.insert(class.name.clone(), class);
        }

        // Parse relationships
        while let Token::Identifier(_) = self.peek() {
            let rel = self.parse_relationship()?;
            diagram.relationships.push(rel);
        }

        Ok(diagram)
    }

    /// Parse a single class block: `class Name { ... }`
    fn parse_class(&mut self) -> Result<Class, String> {
        self.consume(); // Consume 'class' token
        let name = self.expect_identifier()?;
        let mut new_class = Class { name, fields: vec![], methods: vec![] };

        if self.consume() != &Token::OpenBrace {
            return Err("Expected '{' after class name".to_string());
        }

        while self.peek() != &Token::CloseBrace && self.peek() != &Token::Eof {
            let vis = self.parse_visibility();
            
            // Lookahead to distinguish between field (Identifier Identifier)
            // and method (Identifier OpenParen).
            if let (Token::Identifier(_), Token::Identifier(_)) = (self.peek(), self.peek_next()) {
                let f_type = self.expect_identifier()?;
                let f_name = self.expect_identifier()?;
                new_class.fields.push(Field { name: f_name, f_type, visibility: vis });
            } else if let (Token::Identifier(_), Token::OpenParen) = (self.peek(), self.peek_next()) {
                let m_name = self.expect_identifier()?;
                self.consume(); // Consume '('
                self.consume(); // Consume ')'
                new_class.methods.push(Method { name: m_name, visibility: vis });
            } else {
                 return Err(format!("Invalid member definition found: {:?}", self.peek()));
            }
        }
        
        if self.consume() != &Token::CloseBrace {
            return Err("Expected '}' to close class definition".to_string());
        }
        Ok(new_class)
    }
    
    /// Parse an optional visibility modifier. Defaults to Private.
    fn parse_visibility(&mut self) -> Visibility {
        match self.peek() {
            Token::Plus => { self.consume(); Visibility::Public },
            Token::Hash => { self.consume(); Visibility::Protected },
            Token::Minus => { self.consume(); Visibility::Private },
            _ => Visibility::Private, // Default visibility
        }
    }

    /// Parse a relationship line: `From <|-- To`
    fn parse_relationship(&mut self) -> Result<Relationship, String> {
        let from = self.expect_identifier()?;
        
        if self.consume() != &Token::Inheritance {
            return Err("Expected '<|--' for relationship".to_string());
        }
        
        let to = self.expect_identifier()?;
        Ok(Relationship { from, to, rel_type: RelationshipType::Inheritance })
    }
}