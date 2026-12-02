/* -------------------------------------------------------------------------- */
/* Advanced types                                                             */
/* -------------------------------------------------------------------------- */
// keywords: newtype pattern, type aliases, never type (!), dynamically sized
// types (DSTs), Sized, ?Sized

use std::collections::HashMap;
use std::fmt;

/* -------------------------------------------------------------------------- */
/* Newtype pattern for type safety and abstraction                            */
/* -------------------------------------------------------------------------- */
// uses:
// 1. statically enforce that values are never confused (units, ids)
// 2. abstract away implementation details of a type
// 3. (see advanced traits) implement external traits on external types

struct Millimeters(u32);
struct Meters(u32);

fn describe_meters(m: Meters) -> String {
    format!("{} m", m.0)
}

// hides that we store a HashMap<u32, String> internally; we can change it later
// without breaking callers
struct People(HashMap<u32, String>);

impl People {
    fn new() -> Self {
        People(HashMap::new())
    }
    fn add(&mut self, id: u32, name: &str) {
        self.0.insert(id, name.to_string());
    }
    fn name(&self, id: u32) -> Option<&str> {
        self.0.get(&id).map(String::as_str)
    }
}

fn newtypes() {
    println!("--- newtypes ---");
    let m = Meters(3);
    let _mm = Millimeters(3);
    println!("{}", describe_meters(m)); // 3 m
    // describe_meters(_mm); // ERROR: expected Meters, found Millimeters

    let mut people = People::new();
    people.add(1, "Ferris");
    println!("{:?}", people.name(1)); // Some("Ferris")
}

/* -------------------------------------------------------------------------- */
/* Type aliases                                                               */
/* -------------------------------------------------------------------------- */
// - give an existing type another name: `type Name = ExistingType;`
// - NOT a new type: Kilometers and i32 are fully interchangeable
// - main use: reduce repetition of long types
// - also used for std::io::Result<T> = Result<T, io::Error>

type Kilometers = i32;
type Thunk = Box<dyn Fn() + Send + 'static>;

fn takes_long_type(f: Thunk) {
    f();
}

fn returns_long_type() -> Thunk {
    Box::new(|| println!("hi from a thunk"))
}

mod alias {
    use std::io;

    // io::Error is the error type for everything in std::io, so std spells it
    // once as an alias
    pub type Result<T> = std::result::Result<T, io::Error>;

    pub fn parse_port(s: &str) -> Result<u16> {
        s.trim()
            .parse()
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e))
    }
}

fn type_aliases() {
    println!("--- type aliases ---");

    let x: i32 = 5;
    let y: Kilometers = 5;
    println!("x + y = {}", x + y); // 10, no conversion needed

    let f: Thunk = Box::new(|| println!("hi"));
    takes_long_type(f);
    takes_long_type(returns_long_type());

    println!("{:?}", alias::parse_port("8080").ok()); // Some(8080)
    println!("{}", alias::parse_port("nope").is_err()); // true
}

/* -------------------------------------------------------------------------- */
/* The never type: !                                                          */
/* -------------------------------------------------------------------------- */
// - "empty type": a function returning `!` never returns
// - expressions of type ! can coerce into ANY type
// - that's why `match` arms of different types can compile if one arm diverges
// - things of type !: panic!, continue, break, return, loop {} (without break),
//   std::process::exit

#[allow(dead_code)]
fn bar() -> ! {
    panic!("this function never returns");
}

// how Option::unwrap is roughly written: the None arm has type !, which coerces
// to T so both arms have type T
fn my_unwrap<T>(opt: Option<T>) -> T {
    match opt {
        Some(val) => val,
        None => panic!("called `my_unwrap()` on a `None` value"),
    }
}

fn never_type() {
    println!("--- never type ---");

    for s in ["1", "oops", "3"] {
        let n: u32 = match s.parse() {
            Ok(n) => n,
            Err(_) => {
                println!("skipping {s:?}");
                continue; // type !, coerces to u32
            }
        };
        println!("parsed {n}");
    }

    println!("{}", my_unwrap(Some(42))); // 42
}

/* -------------------------------------------------------------------------- */
/* Dynamically sized types (DSTs) and the Sized trait                         */
/* -------------------------------------------------------------------------- */
// - DST (unsized type): size known only at runtime. Examples: str, [T], dyn Trait
// - can't create a variable of, or pass by value, a DST
// - golden rule: DSTs must live behind a pointer (&str, Box<str>, Box<dyn Trait>)
// - the pointer is "fat": it stores the address AND extra info (length, or a
//   vtable for dyn Trait)
// - every generic function has an implicit `T: Sized` bound
// - relax it with `T: ?Sized` ("may or may not be Sized"), and then T must be
//   used behind a pointer

fn show<T: ?Sized + fmt::Debug>(t: &T) {
    println!("{t:?}");
}

trait Shape {
    fn area(&self) -> f64;
}

struct Square(f64);
struct Circle(f64);

impl Shape for Square {
    fn area(&self) -> f64 {
        self.0 * self.0
    }
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.0 * self.0
    }
}

fn dsts() {
    println!("--- DSTs ---");

    // let s1: str = "Hello there!"; // ERROR: size of str unknown at compile time
    let s1: &str = "Hello there!"; // fat pointer: (address, length)
    let s2: Box<str> = "Hi there!".into();
    println!("{s1} / {s2}");

    show("a str"); // T = str
    show(&[1, 2, 3][..]); // T = [i32]
    show(&42); // T = i32

    // dyn Trait is a DST, so it needs a pointer
    let shapes: Vec<Box<dyn Shape>> =
        vec![Box::new(Square(2.0)), Box::new(Circle(1.0))];
    for s in &shapes {
        println!("area = {:.2}", s.area()); // 4.00, 3.14
    }
}

fn main() {
    newtypes();
    type_aliases();
    never_type();
    dsts();
}
