#![allow(dead_code, unused_imports)]
extern crate self as semio_framework_io_base64;
#[path = "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🚪️io/🔤️base64/🦀️.rs"]
mod codec;
pub use codec::*;
#[cfg(not(target_arch = "wasm32"))]
fn encode_picked_base64(bytes: &[u8], cancelled: &dyn Fn() -> bool) -> Result<String, &'static str> {
    use semio_framework_io_base64::{base64_standard_encode_controlled, Base64Control, Base64ControlError};
    let mut progress = |_| !cancelled();
    let encoded = base64_standard_encode_controlled(bytes, &mut Base64Control { maximum_output_bytes: usize::MAX, progress: &mut progress })
        .map_err(|error| if error == Base64ControlError::Cancelled { "import-cancelled" } else { "import-failed" })?;
    if cancelled() { return Err("import-cancelled"); }
    Ok(encoded)
}

fn main() {
    for (input, expected) in [("", ""), ("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"), ("foobar", "Zm9vYmFy")] { assert_eq!(encode_picked_base64(input.as_bytes(), &|| false).unwrap(), expected); }
    let calls = std::cell::Cell::new(0);
    assert_eq!(encode_picked_base64(&vec![37; 10000], &|| { calls.set(calls.get() + 1); calls.get() > 2 }).unwrap_err(), "import-cancelled");
    assert_eq!(calls.get(), 3);
    let calls = std::cell::Cell::new(0);
    assert_eq!(encode_picked_base64(b"f", &|| { calls.set(calls.get() + 1); calls.get() == 3 }).unwrap_err(), "import-cancelled");
    println!("5 encoding vectors and 2 cancellation cases passed");
}
