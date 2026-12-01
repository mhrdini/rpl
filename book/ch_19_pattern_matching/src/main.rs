/* -------------------------------------------------------------------------- */
/* Patterns & matching                                                        */
/* -------------------------------------------------------------------------- */
// pattern -> some combination of the following:
// - literals
// - destructured arrays, enums, structs, or tuples
// - variables
// - wildcards
// - placeholders

// use pattern by comparing it to some value

// where to use patterns:
// - match arms
// - let statements
// - if let conditional expressions = if let, else if, else if let, else
// - while let conditional loops
// - for loops
// - function parameters

/* -------------------------------------------------------------------------- */
/* Refutable vs Irrefutable patterns                                          */
/* -------------------------------------------------------------------------- */
// refutable -> can fail to match for some possible value
// e.g. if let Some(x) = a_value -> will not match if a_value is None

// irrefutable -> will match for any possible value passed
// e.g. let x = 5 -> will match for any value of x

// must use irrefutable patterns because program cannot do anything meaningful
// if the values don't match:
// - function parameters
// - let statements
// - for loops

// can use both irrefutable and refutable patterns, only warning against
// irrefutable patterns because the following are meant to handle possible
// failure:
// - if let expression
// - while let expression
// - let...else statement

// match arms must use refutable patterns, except for last arm, which must be
// irrefutable
// match with single arm can use irrefutable pattern, but can be replaced
// entirely with simpler let statement

fn main() {
    /* ---------------------------------------------------------------------- */
    /* Matching literals                                                      */
    /* ---------------------------------------------------------------------- */
    let x = 1;
    match x {
        1 => println!("one"),
        2 => println!("two"),
        3 => println!("three"),
        _ => println!("anything"),
    }

    /* ---------------------------------------------------------------------- */
    /* Matching named variables                                               */
    /* ---------------------------------------------------------------------- */
    // named variables -> irrefutable patterns
    let x = Some(5);
    let y = 10;

    match x {
        Some(50) => println!("Got 50"),
        // introduce new variable y in inner scope
        Some(y) => println!("Matched, y = {y}"),
        _ => println!("Default case, x = {x:?}"),
    }

    println!("at the end: x = {x:?}, y = {y}");

    /* ---------------------------------------------------------------------- */
    /* Matching multiple patterns                                             */
    /* ---------------------------------------------------------------------- */
    // using | -> as OR expression
    let x = 1;

    match x {
        1 | 2 => println!("one or two"),
        3 => println!("three"),
        _ => println!("anything"),
    }

    /* ---------------------------------------------------------------------- */
    /* Matching ranges of values                                              */
    /* ---------------------------------------------------------------------- */
    // using ..= symtax -> to match INCLUSIVE range of values
    // numeric or char values only

    let x = 5;

    match x {
        1..=5 => println!("one through five"),
        _ => println!("something else"),
    }

    /* ---------------------------------------------------------------------- */

    /* ---------------------------------------------------------------------- */
    /* Destructuring structs                                                  */
    /* ---------------------------------------------------------------------- */
    let p = Point { x: 0, y: 7 };
    let Point { x, y: b } = p;
    assert_eq!(0, x);
    assert_eq!(7, b);

    match p {
        Point { x, y: 0 } => println!("On the x axis at x = {x}"),
        Point { x: 0, y } => println!("On the y axis at y = {y}"),
        Point { x, y } => println!("On neither axis: ({x}, {y})"),
    }

    /* ---------------------------------------------------------------------- */
    /* Destructuring enums                                                    */
    /* ---------------------------------------------------------------------- */
    let msg = Message::ChangeColor(0, 160, 255);

    match msg {
        Message::Quit => {
            println!("The Quit variant has no data to destructure.");
        }
        Message::Move { x, y } => {
            println!("Move in the x dir {x}, in the y dir {y}");
        }
        Message::Write(text) => println!("Text message: {text}"),
        Message::ChangeColor(r, g, b) => {
            println!("Change colour to rgb({r}, {g}, {b})");
        }
        _ => (),
    }

    /* ---------------------------------------------------------------------- */
    /* Destructuring nested structs and enums                                 */
    /* ---------------------------------------------------------------------- */
    let msg = Message::ChangeColorNested(Color::Hsv(0, 160, 255));

    match msg {
        Message::ChangeColorNested(Color::Rgb(r, g, b)) => {
            println!("Change color to rgb({r}, {g}, {b}");
        }
        Message::ChangeColorNested(Color::Hsv(h, s, v)) => {
            println!("Change color to hsv({h}, {s}, {v})");
        }
        _ => (),
    }

    /* ---------------------------------------------------------------------- */
    /* Destructuring tuples                                                   */
    /* ---------------------------------------------------------------------- */
    let ((feet, inches), Point { x, y }) = ((3, 10), Point { x: 3, y: -10 });

    /* ---------------------------------------------------------------------- */
    /* Ignoring values with _                                                 */
    /* ---------------------------------------------------------------------- */
    // _ doesn't bind to any value, so it doesn't move ownership of any values
    // matched with it

    /* ---------------------------------------------------------------------- */
    /* Ignoring remaining parts of a value with ..                            */
    /* ---------------------------------------------------------------------- */
    let origin = Point { x: 0, y: 0 };
    match origin {
        Point { x, .. } => println!("x is {x}"),
    }

    // can only be used ONCE per tuple pattern
    let numbers = (2, 4, 8, 16, 32);
    match numbers {
        (first, .., last) => {
            println!("Some numbers: {first}, {last}");
        } // can't do ambiguous (.., second, ..) as pattern
    }

    /* ---------------------------------------------------------------------- */
    /* Adding conditionals with match guards                                  */
    /* ---------------------------------------------------------------------- */
    let num = Some(4);

    match num {
        Some(x) if x % 2 == 0 => println!("The number {x} is even"),
        Some(x) => println!("The number {x} is odd"),
        None => (),
    }

    let x = 4;
    let y = false;
    match x {
        4..=6 if y => println!("yes"),
        _ => println!("no"),
    }

    /* ---------------------------------------------------------------------- */
    /* Using @ bindings: Creating variable while testing pattern match        */
    /* ---------------------------------------------------------------------- */
    // used to bind to a value in a pattern while also testing it

    let msg = HelloMessage::Greet { id: 5 };
    match msg {
        // captures wahtever value matched the range into a variable named id
        // while ALSO testing that the value matched the range pattern
        HelloMessage::Greet { id: id @ 3..=7 } => {
            println!("Found an id in range: {id}");
        }
        HelloMessage::Greet { id: 10..=12 } => {
            println!("Found an id in another range");
        }
        HelloMessage::Greet { id } => println!("Some other id: {id}"),
    }
}

struct Point {
    x: i32,
    y: i32,
}

enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
    ChangeColorNested(Color),
}

enum Color {
    Rgb(i32, i32, i32),
    Hsv(i32, i32, i32),
}

enum HelloMessage {
    Greet { id: i32 },
}
