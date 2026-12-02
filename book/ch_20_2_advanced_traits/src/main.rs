/* -------------------------------------------------------------------------- */
/* Advanced traits                                                            */
/* -------------------------------------------------------------------------- */
// keywords: associated types, default generic parameters, operator overloading,
// default type parameters, fully qualified syntax, supertraits, newtype pattern for external traits

use std::fmt;
use std::ops::{Add, Deref};

/* -------------------------------------------------------------------------- */
/* Associated types                                                           */
/* -------------------------------------------------------------------------- */
// how:
// 1. specify a type placeholder within trait declaration to use in method
//    signatures
// 2. set concrete type for associated type

// when using generics:
// - can have multiple implementations of trait depending on the concrete type
// - therefore must annotate the type to indicate which implementation we want
//   to use
// when using associated types:
// - can only have ONE implementation for the SINGLE time we choose the concrete
//   type for the trait
struct Counter(u32);

// NOTE: this shadows std::iter::Iterator inside this file. Fine for
// demonstrating associated types, but `for` loops and adapters like `.map()`
// only work with the standard trait.
pub trait Iterator {
    type Item;
    fn next(&mut self) -> Option<Self::Item>;
}

impl Iterator for Counter {
    type Item = u32;

    fn next(&mut self) -> Option<Self::Item> {
        if self.0 < 5 {
            self.0 += 1;
            Some(self.0)
        } else {
            None
        }
    }
}

// the generic equivalent, for contrast: one type can implement it many times
trait GenericIterator<T> {
    fn next(&mut self) -> Option<T>;
}

struct Multi(u32);

impl GenericIterator<u32> for Multi {
    fn next(&mut self) -> Option<u32> {
        self.0 += 1;
        Some(self.0)
    }
}

impl GenericIterator<String> for Multi {
    fn next(&mut self) -> Option<String> {
        self.0 += 1;
        Some(format!("item-{}", self.0))
    }
}

fn associated_types() {
    println!("--- associated types ---");

    // only one possible Item for Counter, so no annotation needed
    let mut c = Counter(0);
    while let Some(n) = c.next() {
        print!("{n} "); // 1 2 3 4 5
    }
    println!();

    // with generics we must say WHICH implementation we mean
    let mut m = Multi(0);
    let a = <Multi as GenericIterator<u32>>::next(&mut m);
    let b = <Multi as GenericIterator<String>>::next(&mut m);
    println!("{a:?} {b:?}"); // Some(1) Some("item-2")
}

/* -------------------------------------------------------------------------- */
/* Default generic type parameters and operator overloading                   */
/* -------------------------------------------------------------------------- */
// - you can overload operators in std::ops by implementing their traits
// - Add is declared as `trait Add<Rhs = Self> { type Output; fn add(self, rhs: Rhs) -> Self::Output; }`
//   so `impl Add for T` means `impl Add<T> for T`
// - override the default to add two different types
// uses of default type parameters:
// 1. extend a type without breaking existing code
// 2. allow customisation in specific cases most users won't need

#[derive(Debug, Copy, Clone, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

// Rhs defaults to Self (Point + Point)
impl Add for Point {
    type Output = Point;

    fn add(self, other: Point) -> Point {
        Point {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

#[derive(Debug)]
struct Millimeters(u32);
struct Meters(u32);

// Rhs overridden (Millimeters + Meters)
impl Add<Meters> for Millimeters {
    type Output = Millimeters;

    fn add(self, other: Meters) -> Millimeters {
        Millimeters(self.0 + other.0 * 1000)
    }
}

fn operator_overloading() {
    println!("--- default generic params / operator overloading ---");

    let p = Point { x: 1, y: 0 } + Point { x: 2, y: 3 };
    println!("{p:?}"); // Point { x: 3, y: 3 }
    assert_eq!(p, Point { x: 3, y: 3 });

    let total = Millimeters(500) + Meters(2);
    println!("{total:?}"); // Millimeters(2500)
}

/* -------------------------------------------------------------------------- */
/* Fully qualified syntax for disambiguation                                  */
/* -------------------------------------------------------------------------- */
// - nothing stops two traits (and the type itself) having a method with the
//   same name
// - methods: call with `Trait::method(&value)`
// - associated functions (no self): need `<Type as Trait>::function()`
// general form: <Type as Trait>::function(receiver_if_method, next_arg, ...);

trait Pilot {
    fn fly(&self);
}

trait Wizard {
    fn fly(&self);
}

struct Human;

impl Pilot for Human {
    fn fly(&self) {
        println!("This is your captain speaking.");
    }
}

impl Wizard for Human {
    fn fly(&self) {
        println!("Up!");
    }
}

impl Human {
    fn fly(&self) {
        println!("*waving arms furiously*");
    }
}

trait Animal {
    fn baby_name() -> String;
}

struct Dog;

impl Dog {
    fn baby_name() -> String {
        String::from("Spot")
    }
}

impl Animal for Dog {
    fn baby_name() -> String {
        String::from("puppy")
    }
}

fn fully_qualified_syntax() {
    println!("--- fully qualified syntax ---");

    let person = Human;
    person.fly(); // inherent method wins: *waving arms furiously*
    Pilot::fly(&person); // This is your captain speaking.
    Wizard::fly(&person); // Up!
    <Human as Wizard>::fly(&person); // same thing, fully spelled out

    println!("A baby dog is called a {}", Dog::baby_name()); // Spot
    // println!("{}", Animal::baby_name()); // ERROR: can't infer which type
    println!("A baby dog is called a {}", <Dog as Animal>::baby_name()); // puppy
}

/* -------------------------------------------------------------------------- */
/* Supertraits                                                                */
/* -------------------------------------------------------------------------- */
// - a trait that requires another trait's functionality
// - `trait A: B` means "to implement A, a type must also implement B"
// - lets A's default methods use B's methods

trait OutlinePrint: fmt::Display {
    fn outline_print(&self) {
        let output = self.to_string(); // available because of the Display supertrait
        let len = output.len();
        println!("{}", "*".repeat(len + 4));
        println!("*{}*", " ".repeat(len + 2));
        println!("* {output} *");
        println!("*{}*", " ".repeat(len + 2));
        println!("{}", "*".repeat(len + 4));
    }
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

// compiles only because Point implements Display
impl OutlinePrint for Point {}

fn supertraits() {
    println!("--- supertraits ---");
    Point { x: 1, y: 3 }.outline_print();
}

/* -------------------------------------------------------------------------- */
/* Newtype pattern to implement external traits on external types             */
/* -------------------------------------------------------------------------- */
// - orphan rule: can implement a trait on a type only if the trait OR the type
//   is local to our crate
// - workaround: wrap the external type in a local tuple struct (thin wrapper)
// - no runtime cost, the wrapper is elided at compile time
// - downside: wrapper doesn't have the inner type's methods
//   - fix 1: re-implement the ones you want
//   - fix 2: implement Deref to expose the inner type's methods

struct Wrapper(Vec<String>);

impl fmt::Display for Wrapper {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "[{}]", self.0.join(", "))
    }
}

impl Deref for Wrapper {
    type Target = Vec<String>;

    fn deref(&self) -> &Vec<String> {
        &self.0
    }
}

fn newtype_pattern() {
    println!("--- newtype pattern ---");

    let w = Wrapper(vec![String::from("hello"), String::from("world")]);
    println!("w = {w}"); // w = [hello, world]
    println!("len = {}", w.len()); // Vec::len via Deref
}

fn main() {
    associated_types();
    operator_overloading();
    fully_qualified_syntax();
    supertraits();
    newtype_pattern();
}
