//! Generates `PiChudnov.h` (the C header for this crate's FFI API).
//!
//! Run with:
//!     cargo run --release --features headers --bin generate-headers
//!
//! The output file lands in the current directory; `package.nix` installs it
//! as `$out/include/PiChudnov.h`.

fn main() -> ::std::io::Result<()> {
    ::pichudnov::generate_headers()
}
