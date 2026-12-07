//! 📋 Native macOS clipboard process and its worker-owned transport.

#[path = "🍎️child.rs"]
mod child;
pub use child::{NATIVE_CLIPBOARD_READ_FLAG, write_clipboard_text};
use child::{ABSENT, TEXT};

#[path = "🛬️port.rs"]
mod port;
pub use port::{MacClipboardReadPort, clipboard_helper_available, configure_native_clipboard_helper};
