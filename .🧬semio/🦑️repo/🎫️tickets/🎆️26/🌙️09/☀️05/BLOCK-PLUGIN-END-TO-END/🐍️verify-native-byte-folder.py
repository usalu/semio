"""🧪 Compile the real native folder security function with the actual blob and tree implementations."""
import os
from pathlib import Path
import subprocess
import tempfile

ticket = Path(__file__).parent
root = Path.cwd()
build = Path(os.environ["SEMIO_PORTABLE_RUST_BUILD"])
actor = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/🎭️actor/📁️actor-folder-persistence-and-watcher/🦀️.rs"
folder = root / "🧰️framework/🔨️modules/📁️filesystem/🫙️blob-folder/🦀️.rs"
fragment = actor.read_text().split("fn secure_folder_references(", 1)[1]
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as temporary:
    out = Path(temporary)
    folder_copy = out / "blob-folder.rs"
    folder_copy.write_text(folder.read_text().replace('#[cfg(test)]\n#[path = "🧪️tests/🦀️.rs"]\nmod tests;', ''))
    source = f'''extern crate self as semio_framework_blob_folder;
#[path = "{folder_copy}"] mod folder;
pub use folder::*;
use std::collections::HashSet;
use semio_framework_pixels_tiles::{{blob_links, image_link, TileLink, TiledImageRef}};
fn secure_folder_references(''' + fragment
    deps = out / "deps"
    deps.mkdir()
    for artifact in build.glob("*/*/out/*"):
        if artifact.suffix in {".rlib", ".rmeta", ".dylib", ".so", ".dll", ".a"}:
            target = deps / artifact.name
            if not target.exists():
                target.symlink_to(artifact)
    flags = []
    for name in ("semio-framework-hash", "semio-framework-pixels-tiles", "semio-framework-replication-mutation"):
        alias = name.replace("-", "_")
        library = sorted((build / name).glob(f"*/*/lib{alias}-*.rlib"))[-1]
        flags.extend(["--extern", f"{alias}={library}", "--extern", f"{alias}={library.with_suffix('.rmeta')}"])
    path = out / "folder.rs"
    path.write_text(source)
    binary = out / "folder-test"
    subprocess.run(["rustc", "--edition=2021", "--test", "-L", f"dependency={deps}", *flags, str(path), "-o", str(binary)], check=True)
    subprocess.run([str(binary), "byte_folder_tests::byte_trees_are_secured_before_folder_publication_and_reopen", "--exact"], check=True)
