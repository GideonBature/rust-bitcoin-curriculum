# Week 4 — In-Class Test Vectors

Use during IC4.1:

```rust
// After implementing Hash::hash for serializable data:
// Hash of ciborium-serialized "abc" pipeline should be deterministic.
let msg = "cohort-test";
// println!("{:?}", Hash::hash(&msg));
```

Easy mining target for IC4.2 / hash hunt:

```rust
// Very easy target — many nonces will match
let target = U256::from(0x0000FFFF_FFFF_FFFFu64); // adjust to your U256 API
```

Crypto sanity check:

```rust
let sk = PrivateKey::generate(); // your API
let pk = sk.public_key();
let sig = sk.sign(b"bitshala");
assert!(pk.verify(b"bitshala", &sig));
assert!(!pk.verify(b"tampered", &sig));
```
