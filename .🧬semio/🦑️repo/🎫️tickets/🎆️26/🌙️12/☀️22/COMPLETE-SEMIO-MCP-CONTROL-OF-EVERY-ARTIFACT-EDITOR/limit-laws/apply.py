"""🧨️ The import and unpacking limit laws move into modules of their own, which hub crates mount with their normal dependencies, so
they run from `🌎️hub` without the foreign packages their former neighbours use. No manifest and no lock file changes.
`--check` verifies the anchors; `--root <tree>` applies to another source tree. A second run writes nothing."""
import pathlib, subprocess, sys
if "--check" not in sys.argv and any("live-tree/view" in argument for argument in sys.argv) and subprocess.run([sys.executable, str(pathlib.Path(__file__).resolve().parents[1] / "view-may-write.py")]).returncode:
    sys.exit(1)
import pathlib, sys

root = pathlib.Path(sys.argv[sys.argv.index("--root") + 1] if "--root" in sys.argv else "/Users/ueli/Documents/semio")
here = pathlib.Path(__file__).parent
texts, created = {}, {}
artifact = root / "✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly"
exchange = artifact / "🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io"
limits, unit, aggregator = exchange / "🧪️tests/🔬️limits/🦀️.rs", exchange / "🧪️tests/🔬️unit/🦀️.rs", artifact / "🦀️.rs"
lowpoly_hub = root / "🌎️hub/🧩️compositions/💠️lowpoly/🦀️.rs"
binary_hub = root / "🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🔢️binary/🦀️.rs"
stdio = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts"
zip_io = f"{stdio}/🎒️zip/🏅️standards/🔖️2.0/🪆️subsets/🧱️base/🚪️io"
deflate_io = f"{stdio}/🗜️deflate/🏅️standards/🔖️rfc1950/🪆️subsets/✳️any/🚪️io"

def read(path):
    if path not in texts:
        texts[path] = path.read_text()
    return texts[path]

def replace(path, old, new, count=1):
    assert read(path).count(old) == count, (str(path.relative_to(root)), old[:80], read(path).count(old))
    texts[path] = read(path).replace(old, new)

def cut(path, start, end):
    """✂️ Takes the text from `start` up to, not including, `end` out of a file and returns it."""
    text = read(path)
    assert text.count(start) == 1, (str(path.relative_to(root)), start[:80], text.count(start))
    head = text.index(start)
    tail = text.index(end, head + len(start))
    texts[path] = text[:head] + text[tail:]
    return text[head:tail]

if "mod import_limits;" in read(lowpoly_hub):
    print("applied already")
    raise SystemExit

replace(limits, "use crate::exchange::import_file;\nuse crate::import::deserializers", "use super::exchange::import_file;\nuse super::import::deserializers")
texts[limits] = read(limits).rstrip("\n") + "\n" + (here / "lowpoly-laws.rs").read_text()

test = "#[semio_framework_async_macros::async_test]\n"
cut(unit, test + "async fn a_face_with_too_many_corners_is_refused_before_it_is_triangulated()", test + "async fn an_archive_is_not_unpacked_beyond_its_budget()")
cut(unit, test + "async fn an_archive_is_not_unpacked_beyond_its_budget()", test)
replace(unit, '    let mut obj = String::from("v 0 0 0\\nv 1 0 0\\nv 0 1 0\\n");\n    obj.push_str(&"f 1 2 3\\n".repeat(crate::scene::MAXIMUM_IMPORT_FACES + 1));\n    assert_eq!(problem("large.obj", obj.as_bytes()), LowpolyFaultKind::MediaTooLarge);\n', "")

replace(aggregator, "use semio_s_artifact_lowpoly_lowpoly_viewer::LowpolyViewer;\n", "use semio_s_artifact_lowpoly_lowpoly_viewer::LowpolyViewer;\n\n/// 🚪️ The artifact's file exchange, format leaves and import limits, for the crates that compose the artifact.\npub use semio_s_artifact_lowpoly_lowpoly_io as io;\n")

mounted = "../../../" + str(limits.relative_to(root))
replace(lowpoly_hub, '#[cfg(test)]\n#[path = "🧪️tests/🔬️surface/🦀️.rs"]\n', f'#[cfg(test)]\nuse semio_s_artifact_lowpoly_lowpoly::io::{{exchange, import, scene}};\n\n#[cfg(test)]\n#[path = "{mounted}"]\nmod import_limits;\n\n#[cfg(test)]\n#[path = "🧪️tests/🔬️surface/🦀️.rs"]\n')

for name, folder, symbols in (("zip", zip_io, "decode_zip_bounded, ZipError, ValueRefusalKind"), ("deflate", deflate_io, "inflate_raw_bounded")):
    codec = root / folder / "🧪️tests/🔬️codec/🦀️.rs"
    law = root / folder / "🧪️tests/🧨️inflation-bound/🦀️.rs"
    opening = "/// 🧨️ LAW: "
    start = read(codec).rindex(opening, 0, read(codec).index("_is_not_" + ("unpacked" if name == "zip" else "inflated") + "_beyond_its_bound()"))
    end = read(codec).find(opening, start + 1)
    end = read(codec).find("\n}\n", start) + len("\n}\n")
    body = read(codec)[start:end]
    assert body.count("#[test]") == 1, (name, "the law is not one test")
    imported = "{" + symbols + "}" if "," in symbols else symbols
    created[law] = f"//! 🧨️ The {name} inflation bound over its neutral fixture, in a module of its own so that a crate with normal dependencies can mount it.\nuse super::{imported};\n\n" + body.replace("semio_framework_value::ValueRefusalKind::", "ValueRefusalKind::")
    imports = "use semio_framework_value::ValueRefusalKind;\n" if name == "zip" else ""
    texts[codec] = read(codec)[:start].rstrip("\n") + "\n\n" + imports + '#[path = "../🧨️inflation-bound/🦀️.rs"]\nmod inflation_bound;\n' + read(codec)[end:]

mounts = "".join(f'\n#[cfg(test)]\n#[path = "../../../../../{folder}/🧪️tests/🧨️inflation-bound/🦀️.rs"]\nmod {name}_inflation_bound;\n' for name, folder in (("zip", zip_io), ("deflate", deflate_io)))
uses = "".join(f"\n#[cfg(test)]\nuse {path};" for path in ("semio_os_kernel::ValueRefusalKind", "semio_s_artifact_stdio_deflate::standards::v_rfc1950::subsets::any::io::inflate_raw_bounded", "semio_s_artifact_stdio_zip::standards::v2_0::subsets::base::io::{decode_zip_bounded, ZipError}"))
texts[binary_hub] = read(binary_hub).rstrip("\n") + "\n" + uses + "\n" + mounts

longest = max(len(str(path)) for path in [*texts, *created])
if "--check" in sys.argv:
    print("anchors hold;", len(texts), "files to change,", len(created), "to create; longest path", longest)
    raise SystemExit
for path, text in {**texts, **created}.items():
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text)
print("applied:", len(texts), "changed,", len(created), "created; longest path", longest)
