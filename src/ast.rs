#[derive(Debug, Clone, PartialEq)]
pub enum Visibility {
    Public,
    Protected,
    Private,
}

#[derive(Debug, Clone)]
pub struct Field {
    pub name: String,
    pub f_type: String,
    pub visibility: Visibility,
}

#[derive(Debug, Clone)]
pub struct Method {
    pub name: String,
    pub visibility: Visibility,
}

#[derive(Debug, Clone)]
pub struct Class {
    pub name: String,
    pub fields: Vec<Field>,
    pub methods: Vec<Method>,
}

#[derive(Debug, Clone)]
pub enum RelationshipType {
    Inheritance,
}

#[derive(Debug, Clone)]
pub struct Relationship {
    pub from: String,
    pub to: String,
    pub rel_type: RelationshipType,
}

#[derive(Debug, Default)]
pub struct ClassDiagram {
    pub classes: std::collections::HashMap<String, Class>,
    pub relationships: Vec<Relationship>,
}