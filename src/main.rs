pub mod ast;
pub mod lexer;
pub mod parser;

use std::collections::HashMap;

use parser::parse_uml;

use raqote::{DrawTarget, SolidSource, Source, StrokeStyle, PathBuilder, DrawOptions, Point};

use crate::ast::ClassDiagram;

const CLASS_WIDTH: f32 = 180.0;
const CLASS_HEIGHT_BASE: f32 = 40.0;
const MEMBER_HEIGHT: f32 = 20.0;
const PADDING: f32 = 50.0;

fn layout(diagram: &ClassDiagram) -> HashMap<String, Point> {
    let mut positions = HashMap::new();
    let mut x = PADDING;
    let mut y = PADDING;
    for (name, _) in &diagram.classes {
        positions.insert(name.clone(), Point::new(x, y));
        x += CLASS_WIDTH + PADDING;
        if x > 800.0 { // Wrap to next row
            x = PADDING;
            y += 250.0;
        }
    }
    positions
}


fn render_diagram_to_file(diagram: &ClassDiagram, path: &str) {
    let positions = layout(diagram);
    let mut dt = DrawTarget::new(1024, 768);

    let black = Source::Solid(SolidSource::from_unpremultiplied_argb(0xff, 0x00, 0x00, 0x00));
    let light_yellow = Source::Solid(SolidSource::from_unpremultiplied_argb(0xff, 0xff, 0xff, 0xe1));
    let gray = Source::Solid(SolidSource::from_unpremultiplied_argb(0xff, 0x88, 0x88, 0x88));
    
    // Render relationships first
    for rel in &diagram.relationships {
        if let (Some(from_pos), Some(to_pos)) = (positions.get(&rel.from), positions.get(&rel.to)) {
            let mut pb = PathBuilder::new();
            pb.move_to(from_pos.x + CLASS_WIDTH / 2.0, from_pos.y);
            pb.line_to(to_pos.x + CLASS_WIDTH / 2.0, to_pos.y + CLASS_HEIGHT_BASE);
            let path = pb.finish();
            dt.stroke(&path, &black, &StrokeStyle::default(), &DrawOptions::default());
        }
    }

    // Render classes
    for (name, class) in &diagram.classes {
        let pos = positions.get(name).unwrap();
        let class_height = CLASS_HEIGHT_BASE + (class.fields.len() + class.methods.len()) as f32 * MEMBER_HEIGHT;

        // Draw class box (fill)
        dt.fill_rect(pos.x, pos.y, CLASS_WIDTH, class_height, &light_yellow, &DrawOptions::default());
        
        // Draw class box (stroke) using a PathBuilder
        let mut pb = PathBuilder::new();
        pb.rect(pos.x, pos.y, CLASS_WIDTH, class_height);
        let rect_path = pb.finish();
        dt.stroke(&rect_path, &gray, &StrokeStyle::default(), &DrawOptions::default());
        
        // Draw separator line
        let mut pb = PathBuilder::new();
        pb.move_to(pos.x, pos.y + CLASS_HEIGHT_BASE - 10.0);
        pb.line_to(pos.x + CLASS_WIDTH, pos.y + CLASS_HEIGHT_BASE - 10.0);
        let path = pb.finish();
        dt.stroke(&path, &gray, &StrokeStyle::default(), &DrawOptions::default());
    }

    dt.write_png(path).expect("Failed to write png");
    println!("✅ Diagram saved to {}", path);
}


// Main function to tie it all together
fn main() {
    let uml_source = r#"
        classDiagram
            class Animal {
                +String name
            }
            class Dog {
                +String breed
                +bark()
            }
            class Cat {
                -int lives
            }
            Animal <|-- Dog
            Animal <|-- Cat
    "#;

    match parse_uml(uml_source.trim()) {
        Ok(diagram) => {
            println!("Successfully parsed UML: \n{:#?}", diagram);
            render_diagram_to_file(&diagram, "diagram.png");
        }
        Err(e) => {
            eprintln!("Failed to parse UML: {}", e);
        }
    }
}