/* -------------------------------------------------------------------------- */
/* Object-oriented programming                                                */
/* -------------------------------------------------------------------------- */
// - keywords: objects, encapsulation, inheritance

// objects -> constructs to package data and behaviour
// object-oriented Rust:
// - struct + enum that has data
// - impl to provide methods on structs and enums

// encapsulation -> hiding implementation details of an object from code that
// uses that object so it data nor behaviour cannot be changed directly, only
// public API is exposed
// encapsulation in Rust:
// - pub keyword to decide which modules, types, functions, and methods, leaving
//   the rest as private by default

// inheritance -> polymorphism mechanism for objects to inherit elements from another
// object's definition, gaining parent's data + behaviour without redefining
// NO inheritance in Rust, but similar concepts that exist include:
// - default trait method implementation, only overriding when providing
// - bounded parametric polymorphism using generics, abstracting over different
//   possible types and trait bounds to impose constraints on what those types
//   must provide -> trait objects

/* -------------------------------------------------------------------------- */
/* Trait objects                                                              */
/* -------------------------------------------------------------------------- */
// - to allow abstraction across common behaviour
//   - allows for multiple concrete types to fill in for the trait object at
//     runtime

// how:
// (1) define a trait
// (2) define a trait object by specifying a pointer type -> dyn keyword ->
// specify relevant trait

// - needs dyn keyword
//   - dynamically sized type (DST) so type size isn't known at compile time
// - needs pointer type
//   - becomes a fat pointer, which contains 2 machine words:
//     (1) one pointing at the data (of a concrete type implementing the trait)
//     (2) one pointing at the vtable, i.e. table of method addresses for that
//     concrete type

// - not "objects" in the OOP sense, as we cannot add data to a trait object

// which pointer type you pick is about ownership:
// (1) &dyn T -> borrowed
// (2) &mut dyn T -> mutably borrowed
// (3) Box<dyn T> -> owned, heap-allocated
// (4) Rc<dyn T> or Arc<dyn T> -> shared ownership

pub trait Drawable {
    fn draw(&self);
}

pub struct Screen {
    pub components: Vec<Box<dyn Drawable>>,
}

impl Screen {
    pub fn run(&self) {
        for component in &self.components {
            component.draw();
        }
    }
}

// Using trait objects vs using generic type parameters with trait bounds:
// - generic type param with trait bound -> substituted with only one concrete
//   type at a time
// - trait object -> substitutable with multiple concrete types

pub struct GenericScreen<T: Drawable> {
    pub components: Vec<T>,
}

impl<T> GenericScreen<T>
where
    T: Drawable,
{
    pub fn run(&self) {
        for component in &self.components {
            component.draw();
        }
    }
}

/* -------------------------------------------------------------------------- */
/* Using trait objects to store different types implementing same trait       */
/* -------------------------------------------------------------------------- */
pub struct Button {
    pub width: u32,
    pub height: u32,
    pub label: String,
}

impl Drawable for Button {
    fn draw(&self) {
        // code for drawing a button
    }
}

pub struct SelectBox {
    pub width: u32,
    pub height: u32,
    pub options: Vec<String>,
}

impl Drawable for SelectBox {
    fn draw(&self) {
        // code to draw a select box
    }
}

fn main() {
    // components within screen must be Box<dyn Drawable> such that the concrete
    // type being encased by Box must implement Drawable to compile
    let screen = Screen {
        components: vec![
            Box::new(SelectBox {
                width: 75,
                height: 10,
                options: vec![
                    String::from("Yes"),
                    String::from("Maybe"),
                    String::from("No"),
                ],
            }),
            Box::new(Button {
                width: 50,
                height: 10,
                label: String::from("OK"),
            }),
        ],
    };

    screen.run();
}
