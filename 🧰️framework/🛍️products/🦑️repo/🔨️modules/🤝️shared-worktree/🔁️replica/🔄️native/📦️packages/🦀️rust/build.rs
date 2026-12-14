//! 🔏️ Embeds the digest of the native sources into the binary (`native-digest.txt` in the output directory, read by `embedded_digest`; `SEMIO_NATIVE_SOURCE_DIGEST` is only an input of this script): the release build of an install compiles a frozen copy of the checkout, so the digest of the sources below the package is the digest of exactly the code that is compiled; a build that is given the digest (`SEMIO_NATIVE_SOURCE_DIGEST` in the environment) embeds that one, a build of the live tree (any profile but release) embeds none, so editing any file of the framework never recompiles this crate.
//! @see ../../../../🩺️attest/🧬️code/🦀️.rs `native_digest`

#[allow(dead_code)]
#[path = "../../../../🩺️attest/🧬️code/🦀️.rs"]
mod code;

use std::{env, fs, path::{Path, PathBuf}};

const NAME: &str = "SEMIO_NATIVE_SOURCE_DIGEST";

fn worktree(from: &Path) -> Option<PathBuf> { from.ancestors().find(|directory| directory.join("rust-toolchain.toml").is_file() && directory.join("🧰️framework").is_dir()).map(Path::to_path_buf) }

fn valid(text: &str) -> bool { text.len() == 64 && text.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) }

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed={NAME}");
    let given = env::var(NAME).ok().filter(|text| valid(text));
    let digest = given.or_else(|| {
        if env::var("PROFILE").as_deref() != Ok("release") { return None; }
        let root = worktree(Path::new(&env::var_os("CARGO_MANIFEST_DIR")?))?;
        for path in code::native_watched(&root) { println!("cargo:rerun-if-changed={}", path.display()); }
        code::native_digest(&root).ok()
    });
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR"));
    fs::write(out.join("native-digest.txt"), digest.unwrap_or_default()).expect("write native-digest.txt");
}
