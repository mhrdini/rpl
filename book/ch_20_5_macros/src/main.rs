/* -------------------------------------------------------------------------- */
/* Macros                                                                     */
/* -------------------------------------------------------------------------- */
// keywords: macro_rules!, declarative macros, procedural macros, derive,
// attribute-like, function-like, token streams
//
// macros vs functions:
// - macros are code that writes code (metaprogramming), expanded at compile
//   time BEFORE type checking
// - can take a variable number of arguments (println!("a"), println!("{} {}", 1, 2))
// - can implement a trait on a type (functions can't, they run at runtime)
// - downside: harder to write/read/debug; must be defined or imported BEFORE use

use std::collections::HashMap;

/* -------------------------------------------------------------------------- */
/* Declarative macros: macro_rules!                                           */
/* -------------------------------------------------------------------------- */
// - work like `match` but on Rust source code: patterns -> replacement code
// - fragment specifiers: expr, ident, ty, tt, pat, stmt, block, literal, ...
// - repetition: $( ... ) sep rep    where rep is * (0+), + (1+), ? (0 or 1)
// - #[macro_export] makes the macro public when the crate is used as a library

// a simplified vec!
#[macro_export]
macro_rules! my_vec {
    // $(,)? allows an optional trailing comma
    ( $( $x:expr ),* $(,)? ) => {
        {
            #[allow(unused_mut)]
            let mut temp = Vec::new();
            $( temp.push($x); )*
            temp
        }
    };
}

// multiple arms + recursion
macro_rules! max {
    ($x:expr) => ($x);
    ($x:expr, $($rest:expr),+) => {{
        let a = $x;
        let b = max!($($rest),+);
        if a > b { a } else { b }
    }};
}

// key => value syntax that no function could accept
macro_rules! hashmap {
    ( $( $k:expr => $v:expr ),* $(,)? ) => {{
        let mut map = HashMap::new();
        $( map.insert($k, $v); )*
        map
    }};
}

// $name:ident lets a macro generate new items (functions, structs, ...)
macro_rules! make_greeter {
    ($name:ident, $greeting:expr) => {
        fn $name(who: &str) {
            println!("{}, {}!", $greeting, who);
        }
    };
}

make_greeter!(say_hello, "Hello");
make_greeter!(say_ahoy, "Ahoy");

fn declarative_macros() {
    println!("--- macro_rules! ---");

    let v = my_vec![1, 2, 3,];
    println!("{v:?}"); // [1, 2, 3]

    println!("{}", max!(3, 9, 4)); // 9

    let scores = hashmap! { "alice" => 10, "bob" => 7 };
    println!("{}", scores["alice"]); // 10

    say_hello("world"); // Hello, world!
    say_ahoy("matey"); // Ahoy, matey!
}

/* -------------------------------------------------------------------------- */
/* Procedural macros                                                          */
/* -------------------------------------------------------------------------- */
// - functions that take a TokenStream and return a TokenStream
// - must live in their own crate with `proc-macro = true`, so they can't be
//   demonstrated inside this single file (the code below is for reference)
// - three kinds:
//
//   1. custom #[derive(...)] macros: generate trait impls for a struct/enum
//        #[derive(HelloMacro)]
//        struct Pancakes;
//
//   2. attribute-like macros: attach to any item, can take arguments
//        #[route(GET, "/")]
//        fn index() {}
//      defined as:
//        #[proc_macro_attribute]
//        pub fn route(attr: TokenStream, item: TokenStream) -> TokenStream
//
//   3. function-like macros: look like function calls, but parse arbitrary
//      tokens (more powerful than macro_rules!, can run any Rust at compile time)
//        let sql = sql!(SELECT * FROM posts WHERE id=1);
//      defined as:
//        #[proc_macro]
//        pub fn sql(input: TokenStream) -> TokenStream
//
// --- example: a derive macro --------------------------------------------------
//
// hello_macro/src/lib.rs (the trait)
//
//     pub trait HelloMacro {
//         fn hello_macro();
//     }
//
// hello_macro_derive/Cargo.toml
//
//     [lib]
//     proc-macro = true
//
//     [dependencies]
//     syn = "2.0"
//     quote = "1.0"
//
// hello_macro_derive/src/lib.rs
//
//     use proc_macro::TokenStream;
//     use quote::quote;
//
//     #[proc_macro_derive(HelloMacro)]
//     pub fn hello_macro_derive(input: TokenStream) -> TokenStream {
//         // parse the tokens into a syntax tree
//         let ast = syn::parse(input).unwrap();
//         // build the trait implementation
//         impl_hello_macro(&ast)
//     }
//
//     fn impl_hello_macro(ast: &syn::DeriveInput) -> TokenStream {
//         let name = &ast.ident;
//         let generated = quote! {
//             impl HelloMacro for #name {
//                 fn hello_macro() {
//                     println!("Hello, Macro! My name is {}!", stringify!(#name));
//                 }
//             }
//         };
//         generated.into()
//     }
//
// usage (in a crate depending on both):
//
//     use hello_macro::HelloMacro;
//     use hello_macro_derive::HelloMacro;
//
//     #[derive(HelloMacro)]
//     struct Pancakes;
//
//     fn main() {
//         Pancakes::hello_macro(); // Hello, Macro! My name is Pancakes!
//     }
//
// - syn parses Rust code into a data structure (DeriveInput has .ident, .data, ...)
// - quote! turns a template with #variables back into tokens
// - stringify! turns an expression into a string literal at compile time

fn main() {
    declarative_macros();
}
