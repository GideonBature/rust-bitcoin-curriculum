// IC2.3 — Copy vs Move
// Predict output before running.

fn main() {
    let a = 42u64;
    let b = a; // Copy
    println!("a={a}, b={b}");

    let s1 = String::from("genesis");
    let s2 = s1; // Move
    println!("s2={s2}");
    // Uncomment and explain the error:
    // println!("s1={s1}");

    let v1 = vec![1, 2, 3];
    let v2 = v1.clone(); // Explicit clone when you need both
    println!("v1 len={}, v2 len={}", v1.len(), v2.len());
}

// Question: Why does `b = a` work for u64 but not `s2 = s1` for String?
