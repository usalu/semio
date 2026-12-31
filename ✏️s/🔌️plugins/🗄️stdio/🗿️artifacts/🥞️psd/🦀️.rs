//! 🥞️ `stdio.psd` codec: bounded, stepped reading and writing of Photoshop PSD and PSB documents.
//! Reading runs in caller-sized steps with progress and cancellation; unknown resources and blocks are kept byte for byte.
//! <https://www.adobe.com/devnet-apps/photoshop/fileformatashtml/>

#[path = "🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs"]
mod schema;
pub use schema::*;

use semio_s_artifact_stdio_psd_compression as compression;
pub use compression::{PsdCompression, PsdError, PsdLanguage, PsdNotice, PSD_NOTICES};

#[path = "🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️decode/🦀️.rs"]
mod decode;
pub use decode::*;

#[path = "🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️encode/🦀️.rs"]
mod encode;
pub use encode::*;

#[path = "🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🎛️adjustments/🦀️.rs"]
mod adjustments;
pub use adjustments::*;

#[path = "🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💄️effects/🦀️.rs"]
mod effects;
pub use effects::*;

#[path = "🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🖼️pixels/🦀️.rs"]
mod pixels;
pub use pixels::*;

#[cfg(test)]
#[path = "🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🦀️.rs"]
mod tests;
