//! 🌉 Native declared file Save over the established program exchange.
#[path = "🧮️declaration.rs"] mod declaration;
#[path = "📥️driver.rs"] mod driver;
#[path = "📤️sink.rs"] mod sink;
#[path = "📦️zip.rs"] mod zip;
#[path = "📎️reference.rs"] mod reference;
#[path = "📂️open.rs"] mod open;
pub use open::import_media;
#[path = "🔁️peer.rs"] mod peer;
#[path = "📸️snapshot.rs"] mod snapshot;
pub use declaration::NativeMediaDeclaration;
pub use driver::NativeSaveOutcome;
pub use peer::{capture_selected_media, read_snapshot_pack, save_media};
pub use sink::{NativeDownloadSink, PreparedNativeDownload};
