use semio_os_kernel::*;
use semio_framework_artifact_reference::{ArtifactDialect,ArtifactRef};
extern crate semio_os_kernel as dsl;
pub use semio_os_kernel as store;
pub use semio_os_kernel::{io_schema, os_dsl, sqlite_snapshot};
pub use semio_os_kernel::{io, os_pack};
pub use semio_os_kernel::os_pack::codec;

#[path = "../../../🧪️tests/🧰️native-support/🦀️.rs"]
mod native_support;
pub use native_support::{fixture_json, original_close, receiving};

use semio_framework_value_testing_allocator as _;

#[path = "../🦀️.rs"]
mod encoding;
#[path = "../../../🪶️native-retirement/🧪️tests/🦀️.rs"]
mod retirement;
#[path = "../../../🧪️tests/💰️allocation/🦀️.rs"]
mod native_allocation_bridge;
