/* -------------------------------------------------------------------------- */
/* Advanced functions and closures                                            */
/* -------------------------------------------------------------------------- */
// keywords: function pointers (fn), Fn / FnMut / FnOnce, constructors as
// functions, returning closures (impl Fn, Box<dyn Fn>)

/* -------------------------------------------------------------------------- */
/* Function pointers                                                          */
/* -------------------------------------------------------------------------- */
// - `fn` (lowercase) is a TYPE: a function pointer. `Fn` (uppercase) is a TRAIT
// - function pointers implement all of Fn, FnMut and FnOnce
//   => anywhere a closure is accepted, a function can be passed
// - prefer a generic bound `F: Fn(..)` in your own APIs so closures AND fns work
// - use `fn` as a parameter type when interfacing with C (which has no closures)

fn add_one(x: i32) -> i32 {
    x + 1
}

fn do_twice(f: fn(i32) -> i32, arg: i32) -> i32 {
    f(arg) + f(arg)
}

// more flexible: accepts fn items, fn pointers and closures (even capturing ones)
fn apply<F: Fn(i32) -> i32>(f: F, arg: i32) -> i32 {
    f(arg)
}

fn function_pointers() {
    println!("--- function pointers ---");

    println!("{}", do_twice(add_one, 5)); // 12

    // a closure that captures nothing coerces to fn
    println!("{}", do_twice(|x| x * 3, 5)); // 30

    let offset = 10;
    println!("{}", apply(move |x| x + offset, 5)); // 15 (captures, so not an fn)
    println!("{}", apply(add_one, 5)); // 6

    // closure vs named function: same result
    let numbers = vec![1, 2, 3];
    let a: Vec<String> = numbers.iter().map(|i| i.to_string()).collect();
    let b: Vec<String> = numbers.iter().map(ToString::to_string).collect();
    println!("{a:?} == {b:?}: {}", a == b);
}

/* -------------------------------------------------------------------------- */
/* Tuple struct / enum variant constructors are functions                     */
/* -------------------------------------------------------------------------- */
// - `Status::Value(3)` is really a call to a function `fn(u32) -> Status`
// - so the constructor can be passed as a function pointer, e.g. to map

#[derive(Debug)]
enum Status {
    Value(u32),
    #[allow(dead_code)]
    Stop,
}

#[derive(Debug)]
struct Meters(u32);

fn constructors() {
    println!("--- constructors as functions ---");

    let statuses: Vec<Status> = (0u32..3).map(Status::Value).collect();
    println!("{statuses:?}"); // [Value(0), Value(1), Value(2)]

    let meters: Vec<Meters> = vec![5, 10].into_iter().map(Meters).collect();
    println!("{meters:?}"); // [Meters(5), Meters(10)]
}

/* -------------------------------------------------------------------------- */
/* Closure traits recap                                                       */
/* -------------------------------------------------------------------------- */
// FnOnce: may move captured values out; can only be called once
// FnMut:  may mutate captured values; can be called many times
// Fn:     only reads captured values (or captures nothing); callable many times
// every Fn is also FnMut, and every FnMut is also FnOnce

fn call_once<F: FnOnce() -> String>(f: F) -> String {
    f()
}

fn call_mut<F: FnMut()>(mut f: F) {
    f();
    f();
}

fn closure_traits() {
    println!("--- closure traits ---");

    let name = String::from("Ferris");
    // moves `name` out when called => FnOnce
    println!("{}", call_once(move || name));

    let mut count = 0;
    call_mut(|| count += 1); // mutates captured state => FnMut
    println!("count = {count}"); // 2
}

/* -------------------------------------------------------------------------- */
/* Returning closures                                                         */
/* -------------------------------------------------------------------------- */
// - closures are represented by traits, so you can't return one as a bare type
// - option 1: `impl Fn(..)`: one concrete (anonymous) closure type
// - option 2: `Box<dyn Fn(..)>`: when you must return DIFFERENT closures, or
//   store several in a collection
// - every closure has its own unique type, even with identical signatures,
//   which is why `impl Fn` can't pick between two closures at runtime

fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n
}

fn make_op(kind: &str) -> Box<dyn Fn(i32) -> i32> {
    match kind {
        "double" => Box::new(|x| x * 2),
        "negate" => Box::new(|x| -x),
        _ => Box::new(|x| x),
    }
}

fn returning_closures() {
    println!("--- returning closures ---");

    let add5 = make_adder(5);
    println!("{}", add5(10)); // 15

    println!("{}", make_op("double")(21)); // 42
    println!("{}", make_op("negate")(7)); // -7
    println!("{}", make_op("other")(7)); // 7

    // a collection of different callables needs trait objects
    let mut handlers: Vec<Box<dyn Fn(i32) -> i32>> = Vec::new();
    handlers.push(Box::new(add_one)); // plain fn
    handlers.push(Box::new(|x| x * 2)); // closure
    handlers.push(Box::new(make_adder(10))); // impl Fn

    let result = handlers.iter().fold(1, |acc, h| h(acc));
    println!("{result}"); // ((1 + 1) * 2) + 10 = 14
}

fn main() {
    function_pointers();
    constructors();
    closure_traits();
    returning_closures();
}
