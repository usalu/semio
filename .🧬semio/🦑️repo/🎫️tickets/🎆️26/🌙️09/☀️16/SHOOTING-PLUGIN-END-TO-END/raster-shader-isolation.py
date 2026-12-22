"""🧪️ Parses and validates the three world mesh shader variants with the cached naga, without cargo."""
from pathlib import Path
import subprocess
import sys

out = Path(__file__).resolve().parent / "🗑️generated" / "raster-build"
out.mkdir(parents=True, exist_ok=True)
root = next(parent for parent in out.parents if (parent / "AGENTS.md").is_file())
rustc = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"
module = next(root.glob("🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/*draw/*shaders/*world3d-shader-and-edits/🦀️.rs"))
harness = out / "shader-harness.rs"
harness.write_text(f'''#![allow(dead_code)]
#[path = "{module}"]
mod shaders;
fn main() {{
    let mut painted = shaders::WORLD3D_SHADER.to_string();
    for (anchor, _) in shaders::WORLD3D_PAINTED_SHADER_EDITS {{
        assert_eq!(painted.matches(anchor).count(), 1, "painted anchor {{anchor}}");
    }}
    for (name, source) in [("plain", shaders::WORLD3D_SHADER.to_string()), ("painted", shaders::world3d_painted_shader()), ("authored", shaders::world3d_authored_shader())] {{
        let module = naga::front::wgsl::parse_str(&source).unwrap_or_else(|error| panic!("{{name}}: {{}}", error.emit_to_string(&source)));
        naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::default()).validate(&module).unwrap_or_else(|error| panic!("{{name}}: {{error:?}}"));
        println!("{{name}}: valid WGSL, {{}} bytes", source.len());
    }}
}}
''', encoding="utf-8")
for cache in sorted((root / ".cache/b/r/m/u/l").glob("*/debug/build")):
    links = [f"-Ldependency={path}" for path in cache.glob("*/*/out")]
    for library in sorted(cache.glob("naga/*/out/libnaga-*.rlib")):
        externs = [f"--extern=naga={file}" for file in (library.with_suffix(".rmeta"), library) if file.is_file()]
        binary = out / "raster-shaders"
        build = subprocess.run([rustc, "--edition=2021", "--crate-name=shaders", *links, *externs, harness, "-o", binary], capture_output=True, text=True)
        if build.returncode == 0:
            print(f"compiled against {cache.relative_to(root)}")
            sys.exit(subprocess.run([binary]).returncode)
        print(f"{library.relative_to(root)}: {build.stderr[:1500]}")
sys.exit("no cached naga compiled the shader harness")
