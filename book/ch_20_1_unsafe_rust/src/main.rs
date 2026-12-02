/* -------------------------------------------------------------------------- */
/* Unsafe Rust                                                                */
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

/* -------------------------------------------------------------------------- */
/* The 5 unsafe superpowers                                                   */
/* -------------------------------------------------------------------------- */
// (1) Dereference a raw pointer
// (2) Call an unsafe function or method
// (3) Access or modify a mutable static variable
// (4) Implement an unsafe trait
// (5) Access fields of unions

use std::slice;

static mut COUNTER: u32 = 0;

unsafe fn add_to_count(inc: u32) {
    unsafe {
        COUNTER += inc;
    }
}

fn main() {
    /* ---------------------------------------------------------------------- */
    /* Raw pointers                                                           */
    /* ---------------------------------------------------------------------- */
    let mut num = 5;
    let r1 = &raw const num;
    let r2 = &raw mut num;

    unsafe {
        println!("r1 is: {}", *r1);
        println!("r2 is: {}", *r2);
    }

    /* ---------------------------------------------------------------------- */
    /* Calling unsafe functions or methods                                    */
    /* ---------------------------------------------------------------------- */
    unsafe {
        dangerous();
    }

    let mut v = [1, 2, 3, 4, 5, 6];
    let r = &mut v[..];

    unsafe {
        let (a, b) = split_at_mut(r, 3);
        assert_eq!(a, &mut [1, 2, 3]);
        assert_eq!(b, &mut [4, 5, 6]);
    }

    /* ---------------------------------------------------------------------- */
    /* Accessing or modifying a mutable static variable                       */
    /* ---------------------------------------------------------------------- */
    // for SAFETY, we must manually guarantee that this is done on ONE SINGLE
    // THREAD AT A TIME
    unsafe {
        add_to_count(3);
        println!("COUNTER: {}", *(&raw const COUNTER));
    }
}

unsafe fn dangerous() {}

unsafe fn split_at_mut(
    values: &mut [i32],
    mid: usize,
) -> (&mut [i32], &mut [i32]) {
    let len = values.len();
    // access raw pointer of a slice:
    // - from values (mutable slice to i32 values)
    // - get raw pointer with type *mut i32
    let ptr = values.as_mut_ptr();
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
