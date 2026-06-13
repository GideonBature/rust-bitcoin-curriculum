// IC3.4 — Fix each function so it compiles.

pub fn first_bug() -> String {
    let mut s = String::from("hello");
    let r = &s;
    s.push_str(" world");
    r.clone()
}

pub fn second_bug(v: &mut Vec<u64>) -> &u64 {
    v.push(1);
    &v[0]
}

pub fn third_bug(data: &mut [u8]) {
    let a = &data[0];
    data[1] = 42;
    println!("{}", a);
}

// Hints:
// - Shorten mutable borrow scope
// - Don't return references to vec internals across push
// - Split borrows across different indices carefully
