// IC2.2 — Fix the ownership errors.
// Run: rustc ownership_chain.rs && ./ownership_chain
// Or paste into a binary crate main.rs

fn append_exclamation(s: String) -> String {
    s + "!"
}

fn main() {
    let label = String::from("block");
    let loud = append_exclamation(label);
    println!("{}", loud);
    // ERROR: use `label` here after move — fix by borrowing or cloning
    // println!("original: {}", label);

    let mut nonce = 0u64;
    increment(&mut nonce);
    println!("nonce: {}", nonce);

    let header = String::from("000000abc");
    print_twice(&header);
    print_twice(&header);
}

fn increment(n: &mut u64) {
    *n += 1;
}

fn print_twice(s: &str) {
    println!("{s}");
}
