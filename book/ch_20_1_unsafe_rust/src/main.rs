/* -------------------------------------------------------------------------- */
/* Unsafe Rust                                                                */
/* -------------------------------------------------------------------------- */
// keywords: unsafe, raw pointers, unsafe functions, safe abstractions, extern /
// FFI, mutable statics, unsafe traits, unions, Miri

use std::ffi::{CString, c_char};
use std::slice;

/* -------------------------------------------------------------------------- */
/* Unsafe, safe and extern keywords                                           */
/* -------------------------------------------------------------------------- */
// use _ keyword on a block:
// - unsafe -> to start working with unsafe code
// - safe -> to explicitly say that it is safe to call
// - extern -> to create & use FFI (foreign function interface)
//   - to call another language's ABI (application binary interface) -> unsafe
//     extern "ABI"
//   - to declare rust functions callable from other languages -> pub extern
//     "ABI" fn .. + must add #[unsafe(no_mangle)] annotation
//     - mangling -> when a compiler changes the name we've given a function to
//       a different, less human-readable name that contains more information
//       for compilation purposes
// - `unsafe` does NOT turn off the borrow checker, it only unlocks the 5
//   superpowers below and makes YOU responsible for upholding safety
// - keep unsafe blocks as small as possible so bugs are easy to locate
// - best practice: wrap unsafe code in a safe abstraction (safe API)

/* -------------------------------------------------------------------------- */
/* The 5 unsafe superpowers                                                   */
/* -------------------------------------------------------------------------- */
// (1) Dereference a raw pointer
// (2) Call an unsafe function or method
// (3) Access or modify a mutable static variable
// (4) Implement an unsafe trait
// (5) Access fields of unions

/* -------------------------------------------------------------------------- */
/* (1) Raw pointers                                                           */
/* -------------------------------------------------------------------------- */
// - *const T (immutable) and *mut T (mutable); the `*` is part of the name
// - can be declared in safe code
// - dereferencing them requires unsafe
// - may be null, may alias, and are not automatically cleaned up
// - no borrowing rules: can have *const and *mut to the same data at once
// - use `&raw const` / `&raw mut` to create them directly, without making an
//   intermediate reference

fn raw_pointers() {
    println!("--- raw pointers ---");

    let mut num = 5;

    // - can be declared in safe code
    let r1 = &raw const num;
    let r2 = &raw mut num;

    // - dereferencing them requires unsafe
    unsafe {
        println!("r1 is: {}", *r1); // 5
        println!("r2 is: {}", *r2); // 5

        // writing through r2 while r1 exists would be rejected for references,
        // but is allowed (and our responsibility) with raw pointers
        *r2 += 1;
        println!("r1 is now: {}", *r1); // 6
    }
}

/* -------------------------------------------------------------------------- */
/* (2) Calling unsafe functions or methods                                    */
/* -------------------------------------------------------------------------- */
// - `unsafe fn` means the function has requirements the compiler can't check
//   that the CALLER must uphold
// - calling it requires an unsafe block
// - the body of an unsafe fn should still use an unsafe block for unsafe ops

unsafe fn dangerous() {}

fn unsafe_functions() {
    println!("--- unsafe functions ---");

    unsafe {
        dangerous();
    }
}

/* -------------------------------------------------------------------------- */
/* Creating a safe abstraction over unsafe code                               */
/* -------------------------------------------------------------------------- */
// - containing unsafe code in a function does NOT mean the whole function must
//   be marked unsafe
// - example: slice::split_at_mut. The borrow checker can't see that the two
//   halves don't overlap, so we use raw pointers and from_raw_parts_mut
// - the function itself is SAFE because the assert upholds the invariant
//   (callers can't misuse it)
// - from_raw_parts_mut is unsafe because it trusts that ptr is valid and
//   that the length is correct

fn split_at_mut(values: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
    let len = values.len();
    // access raw pointer of a slice:
    // - from values (mutable slice to i32 values)
    // - get raw pointer with type *mut i32
    let ptr = values.as_mut_ptr();

    // upholds the safety requirement of the unsafe block below
    assert!(mid <= len);

    unsafe {
        (
            // from ptr -> mid items long
            slice::from_raw_parts_mut(ptr, mid),
            // from ptr+mid -> len-mid items long
            slice::from_raw_parts_mut(ptr.add(mid), len - mid),
        )
    }
}

fn safe_abstraction() {
    println!("--- safe abstraction ---");

    let mut v = [1, 2, 3, 4, 5, 6];
    let r = &mut v[..];

    // no unsafe needed by the caller
    let (a, b) = split_at_mut(r, 3);
    assert_eq!(a, &mut [1, 2, 3]);
    assert_eq!(b, &mut [4, 5, 6]);
    println!("{a:?} {b:?}"); // [1, 2, 3] [4, 5, 6]

    // split_at_mut(r, 99); // would panic at the assert instead of causing UB
}

/* -------------------------------------------------------------------------- */
/* Using extern functions to call external code (FFI)                         */
/* -------------------------------------------------------------------------- */
// - `unsafe extern "C"` block declares functions from another language
//   ("C" = the ABI, i.e. how the call is made at assembly level)
// - functions in the block are unsafe to call by default
// - mark one with `safe` if we know it upholds the invariants -> callable
//   without an unsafe block
// - other direction: expose a Rust function to other languages with
//   `pub extern "C" fn` + #[unsafe(no_mangle)] so its name isn't changed

unsafe extern "C" {
    // from the C standard library: safe for any i32
    safe fn abs(input: i32) -> i32;
    // takes a raw pointer to a null-terminated string: unsafe (default)
    fn strlen(s: *const c_char) -> usize;
}

// callable from C, under the exact name `call_from_c`
#[unsafe(no_mangle)]
pub extern "C" fn call_from_c() {
    println!("Just called a Rust function from C!");
}

fn ffi() {
    println!("--- extern / FFI ---");

    println!("Absolute value of -3 according to C: {}", abs(-3)); // 3

    let s = CString::new("hello").unwrap();
    let len = unsafe { strlen(s.as_ptr()) };
    println!("strlen: {len}"); // 5
}

/* -------------------------------------------------------------------------- */
/* (3) Accessing or modifying a mutable static variable                       */
/* -------------------------------------------------------------------------- */
// - static = global variable with a fixed memory address ('static lifetime)
// - immutable statics are safe, `static mut` access is unsafe
// - for SAFETY, we must manually guarantee that this is done on ONE SINGLE
//   THREAD AT A TIME (otherwise: data races)
// - read through a raw pointer (&raw const) instead of creating a reference
//   to a static mut, which is denied by default in edition 2024
// - prefer a thread-safe smart pointer (Mutex, atomics) whenever possible

static mut COUNTER: u32 = 0;

unsafe fn add_to_count(inc: u32) {
    unsafe {
        COUNTER += inc;
    }
}

fn mutable_statics() {
    println!("--- mutable statics ---");

    unsafe {
        add_to_count(3);
        println!("COUNTER: {}", *(&raw const COUNTER)); // 3
    }
}

/* -------------------------------------------------------------------------- */
/* (4) Implementing an unsafe trait                                           */
/* -------------------------------------------------------------------------- */
// - a trait is unsafe when at least one method has an invariant the compiler
//   can't verify
// - declare with `unsafe trait`, implement with `unsafe impl`
// - by writing `unsafe impl` we promise to uphold those invariants
// - e.g. Send and Sync: auto-implemented, but a type containing a raw pointer
//   is NOT, and we'd need `unsafe impl Send for T {}` to opt in

unsafe trait ZeroInit {
    // implementors promise the all-zero bit pattern is a valid value
    fn zeroed() -> Self;
}

unsafe impl ZeroInit for u32 {
    fn zeroed() -> Self {
        0
    }
}

fn unsafe_traits() {
    println!("--- unsafe traits ---");

    println!("{}", <u32 as ZeroInit>::zeroed()); // 0
}

/* -------------------------------------------------------------------------- */
/* (5) Accessing fields of a union                                            */
/* -------------------------------------------------------------------------- */
// - like a struct, but only ONE field is in use at a time, all share memory
// - mostly used to interface with unions in C code
// - #[repr(C)] gives it C's memory layout
// - writing a field is safe, reading is unsafe: Rust can't know which field
//   currently holds valid data

#[repr(C)]
union IntOrFloat {
    i: u32,
    f: f32,
}

fn unions() {
    println!("--- unions ---");

    let u = IntOrFloat { f: 1.0 };
    let bits = unsafe { u.i }; // reinterpret the float's bits as an integer
    println!("{bits:#x}"); // 0x3f800000
}

/* -------------------------------------------------------------------------- */
/* Using Miri to check unsafe code                                            */
/* -------------------------------------------------------------------------- */
// - Miri is an official tool that detects undefined behaviour at runtime
//   (dangling pointers, out-of-bounds, invalid values, data races, ...)
// - it only finds bugs on the paths that actually run, so it supplements, not
//   replaces, careful reasoning about safety
// - install: rustup +nightly component add miri
// - run:     cargo +nightly miri run   (or: cargo +nightly miri test)

fn main() {
    raw_pointers();
    unsafe_functions();
    safe_abstraction();
    ffi();
    mutable_statics();
    unsafe_traits();
    unions();
}
