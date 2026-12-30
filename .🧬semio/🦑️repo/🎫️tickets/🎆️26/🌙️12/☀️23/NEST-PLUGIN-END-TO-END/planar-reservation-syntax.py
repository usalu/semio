from pathlib import Path
import subprocess
root = Path("✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any")
files = [
 "🧬️schema/📸️snapshot/🦀️.rs",
 "🧬️schema/📸️snapshot/🧾️validation/🦀️.rs",
 "🧬️schema/🔺️diff/🦀️.rs",
 "🧬️schema/🧬️mutations/🦀️.rs",
 "🧬️schema/🧬️mutations/📦️packages/🦀️rust/🦀️.rs",
 "🧬️schema/🧬️mutations/🧷️change-copy-states/🦀️.rs",
 "🧬️schema/🧬️mutations/🧷️change-copy-states/🧪️tests/🔬️unit/🦀️.rs",
 "🧬️schema/🧬️mutations/🧷️change-placement/🦀️.rs",
 "🧬️schema/🧬️mutations/🧷️change-placements/🦀️.rs",
 "🧬️schema/🧬️mutations/🧰️support/🦀️.rs",
 "🚪️io/📝️text/🧬️mutations/🦀️.rs",
 "🚪️io/📝️text/📸️snapshot/🦀️.rs",
 "🚪️io/📝️text/📸️snapshot/🛬️native/🦀️.rs",
 "🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs",
]
rustfmt = next(Path.home().glob(".rustup/toolchains/nightly-*/bin/rustc"))
for file in files:
    result = subprocess.run([str(rustfmt), "--edition=2021", "--crate-name", "planar_check", "-Zunpretty=ast-tree", str(root / file)], text=True, capture_output=True)
    if result.returncode:
        raise SystemExit(file + "\n" + result.stderr)
print("nightly rustc parsed", len(files), "planar Rust files; no type checking")
