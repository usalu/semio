"""Run a bounded typecheck of live sources against one measured Wasm metadata cut."""
from pathlib import Path
from tempfile import TemporaryDirectory
import hashlib
import json
import os
import re
import subprocess
import sys

ticket = Path(__file__).resolve().parent
cache = Path("/Volumes/SemioBuild/state/b/r/m/u/l/p332654")
target = cache / "wasm32-wasip2/release/build"
host = cache / "release/build"
toolchain = "nightly-2026-07-20"
nest_root = Path("✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d")
work = ticket / "🗑️generated"
inputs = {
    "run": nest_root / "🔨️modules/⏯️run/📦️packages/🦀️rust/Cargo.toml",
    "v1": nest_root / "🏅️standards/🔖️1/📦️packages/🦀️rust/Cargo.toml",
    "model": nest_root / "🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/Cargo.toml",
    "projection": Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👷️job/📸️projection/📦️packages/🦀️rust/Cargo.toml"),
    "decl-app": Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/📦️packages/🦀️rust/Cargo.toml"),
    "decl-original-read": Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👷️job/📖️original-read/📦️packages/🦀️rust/Cargo.toml"),
    "decl-views": Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/📦️packages/🦀️rust/Cargo.toml"),
    "ledger": Path("🧰️framework/🔨️modules/⏯️tool-run/📦️packages/🦀️rust/Cargo.toml"),
    "presentation": Path("🧰️framework/🔨️modules/⏯️tool-run/📊️progress/🪟️presentation/📦️packages/🦀️rust/Cargo.toml"),
    "ui": Path("🧰️framework/🔨️modules/🖱️ui/🧬️contract/📦️packages/🦀️rust/Cargo.toml"),
    "engine": nest_root.parent.parent / "⚙️engine/📦️packages/🦀️rust/Cargo.toml",
    "planar": nest_root.parent.parent / "⚙️engine/◻️planar/📦️packages/🦀️rust/Cargo.toml",
    "geometry": nest_root.parent.parent / "⚙️engine/🔷️geometry/📦️packages/🦀️rust/Cargo.toml",
}

schema = nest_root / "🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema"
for name, path in {
    "schema": "",
    "inferences": "💡️inferences",
    "diff": "🔺️diff",
    "mutations": "🧬️mutations",
    "inventory": "🧬️mutations/🧩️create-part",
    "placements": "🧬️mutations/✋️move-placements",
}.items():
    inputs[name] = schema / path / "📦️packages/🦀️rust/Cargo.toml"

inputs["interchange"] = schema.parent / "🚪️io/🔁️interchange/📦️packages/🦀️rust/Cargo.toml"
inputs["viewer"] = schema.parent / "👁️viewer/📦️packages/🦀️rust/Cargo.toml"
inputs["editor"] = nest_root / "📦️packages/🦀️rust/Cargo.toml"
inputs["original"] = Path("🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned/🧳️original/📦️packages/🦀️rust/Cargo.toml")
inputs["json"] = Path("🧰️framework/🔨️modules/🎒️pack/🔤️json/📦️packages/🦀️rust/Cargo.toml")



json_root = Path("🧰️framework/🔨️modules/🎒️pack/🔤️json")
for name, owner in {
    "json-paid-source": "📥️decode/🫳️borrowed/🎟️paid-window",
    "json-core": "🧱️core",
}.items():
    inputs[name] = json_root / owner / "📦️packages/🦀️rust/Cargo.toml"

inputs.update({
    '3d-core': Path('✏️s/🔌️plugins/\U0001faba️nest/🗿️artifacts/🧊️3d/🔨️modules/🧮️core/📦️packages/🦀️rust/Cargo.toml'),
    '3d-editor': Path('✏️s/🔌️plugins/\U0001faba️nest/🗿️artifacts/🧊️3d/📦️packages/🦀️rust/Cargo.toml'),
    '3d-editor-model': Path('✏️s/🔌️plugins/\U0001faba️nest/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/Cargo.toml'),
    '3d-mut-any': Path('✏️s/🔌️plugins/\U0001faba️nest/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/Cargo.toml'),
    '3d-mut-inventory': Path('✏️s/🔌️plugins/\U0001faba️nest/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧩️create-part/📦️packages/🦀️rust/Cargo.toml'),
    '3d-mut-placements': Path('✏️s/🔌️plugins/\U0001faba️nest/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🚚️move-placements/📦️packages/🦀️rust/Cargo.toml'),
    '3d-run': Path('✏️s/🔌️plugins/\U0001faba️nest/🗿️artifacts/🧊️3d/🔨️modules/📦️packages/🦀️rust/Cargo.toml'),
    '3d-scene': Path('✏️s/🔌️plugins/\U0001faba️nest/🗿️artifacts/🧊️3d/🔨️modules/🖼️scene/📦️packages/🦀️rust/Cargo.toml'),
    '3d-schema': Path('✏️s/🔌️plugins/\U0001faba️nest/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📦️packages/🦀️rust/Cargo.toml'),
    '3d-v1': Path('✏️s/🔌️plugins/\U0001faba️nest/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/📦️packages/🦀️rust/Cargo.toml'),
    'solid': Path('✏️s/🔌️plugins/\U0001faba️nest/⚙️engine/🔷️solid/📦️packages/🦀️rust/Cargo.toml'),
    'spatial': Path('✏️s/🔌️plugins/\U0001faba️nest/⚙️engine/🧊️spatial/📦️packages/🦀️rust/Cargo.toml'),
})

def attribute(section, key):
    return re.search(r'^ *'+key+r'\s*=\s*"([^"]+)"',section,re.M).group(1)

def manifest_details(file):
    doc = file.read_text()
    sections = {match[1]:match[2] for match in re.finditer(r'^\[([^\]]+)\][^\S\n]*\n(.*?)(?=^\[|\Z)',doc,re.M | re.S)}
    package, library = sections["package"], sections.get("lib", 'path = "src/lib.rs"')
    def package_attribute(key):
        if f"{key}.workspace = true" not in package:
            return attribute(package,key)
        root = file.parent / attribute(package,"workspace") / "Cargo.toml"
        workspace = root.read_text().split("[workspace.package]", 1)[1].split("\n[", 1)[0]
        return attribute(workspace,key)
    return package_attribute("name"), package_attribute("edition"), package_attribute("version"), file.parent / attribute(library,"path"), sections["dependencies"]

def available(build, linking):
    outputs = {}
    for unit in build.glob("*/*/out"):
        for file in unit.iterdir():
            if file.suffix in (".rmeta", ".dylib", ".rlib") and file.name.startswith("lib"):
                stem = file.name[3:-len(file.suffix)]
                if file.suffix == ".rlib" and not linking:
                    continue
                if stem not in outputs or file.suffix != ".rmeta":
                    outputs[stem] = file
    return outputs

def digest_record(f):
    return json.loads(f.with_name(f.name + ".semio-key").read_text())["sha256"]

def main(args, directory):
    linking = "--link" in args
    keep_mir = any(arg.endswith("-mono") for arg in args)
    args = [arg for arg in args if arg != "--link"]
    libs = directory / "deps"
    libs.mkdir()
    target_choices, host_choices = available(target, linking), available(host, linking)
    choices = {**host_choices, **target_choices}
    for file in choices.values():
        (libs/file.name).symlink_to(file)
        if linking and file.suffix == ".rlib" and file.with_suffix(".rmeta").is_file():
            sidecar = file.with_suffix(".rmeta")
            (libs/sidecar.name).symlink_to(sidecar)
    overlays = {}
    for arg in args:
        if arg in ("curve-seed-runtime", "curve-receiver-runtime"):
            receiver = (nest_root / "🔨️modules/📥️curve-intake/📥️curve-seed/🦀️.rs").resolve()
            declaration = next((nest_root/"🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor").rglob("🏃️run-core.rs")).read_text()
            parts = []
            for name in ("curve_frame_allowed", "curve_frame_members_allowed"):
                start = declaration.index("fn "+name+"(")
                parts.append(declaration[start:declaration.index("\n}",start)+2].replace("fn ", "pub fn ",1))
            source = directory/"seed_test.rs"
            source.write_text(f'#[path = "{receiver}"] mod curve_seed;\nextern crate self as semio_s_artifact_nest_2d_run;\nmod nest {{'+"\n".join(parts)+"}")
            witness = (ticket/"curve-seed-wasi-witness.rs").read_text()
            fixture = receiver.parent/"🧪️tests/fixture.json"
            if arg == "curve-receiver-runtime":
                native = (nest_root/"🔨️modules/⏯️run/🧭️curve-receiver.rs").resolve()
                close = native.with_name("♻️curve-receiver-close.rs")
                with source.open("a") as f:
                    f.write(f'\npub use semio_s_artifact_nest_2d_v1::inferences;\n#[path = "{native}"] mod curve_receiver;\n#[path = "{close}"] mod curve_receiver_close;\n')
            with source.open("a") as f:
                f.write(witness.replace("@FIXTURE@", str(fixture)).replace("@TYPED_FIXTURE@", str(ticket/"curve-receiver-result.json"))
                    .replace("@SPAN_FIXTURE@", str(ticket/"json-paid-source-spans.json")))
            base = "semio-s-artifact-nest-2d-run"
            fp, = (target/base).glob("*/fingerprint/lib-*.json")
            rmeta = next((fp.parent.parent/"out").glob(f"*{fp.parent.parent.name}.rmeta"))
            closure = dict(json.loads(rmeta.with_name(rmeta.name+".semio-deps").read_text())["dependencies"])
            ext = {"semio_plugin": overlays["semio_plugin_decl_projection"], "semio_framework_tool_run": overlays["semio_framework_tool_run"], "semio_framework_tool_run_presentation": overlays["semio_framework_tool_run_presentation"]}
            names = ("semio_framework_value", "semio_framework_job", "semio_framework_pack_json", "semio_framework_tool_run_entities", "serde_json")
            if arg == "curve-receiver-runtime":
                names += ("semio_s_artifact_nest_2d_v1", "semio_framework_job_native_turn")
            for name in names:
                if name in overlays:
                    ext[name] = overlays[name]
                    continue
                options = [key for key in closure if key.rsplit("-",1)[0] == name and key in target_choices]
                if not options:
                    options = [key for key in target_choices if key.rsplit("-",1)[0] == name]
                    options = list({digest_record(choices[key]):key for key in options}.values())
                key, = options
                file = target_choices[key]
                assert file.suffix == (".rlib" if linking else ".rmeta") and hashlib.sha256(file.read_bytes()).hexdigest() == digest_record(file)
                metadata = file.with_suffix(".rmeta")
                assert hashlib.sha256(metadata.read_bytes()).hexdigest() == digest_record(metadata)
                ext[name] = metadata
            output = directory/("curve-seed.wasm" if linking else "libnest_curve_seed_test.rmeta")
            arguments = ["rustup","run",toolchain,"rustc",str(source),"--crate-name","nest_curve_seed_test","--edition=2021","--test","--target=wasm32-wasip2","-Zthreads=1","-Copt-level=0","-Cdebuginfo=0","--emit=link" if linking else "--emit=metadata","-L",f"dependency={libs}","-L",f"dependency={directory}","-o",str(output)]
            if "semio_framework_pack_json" in overlays:
                arguments.extend(("--cfg", "curve_span_witness"))
            if arg == "curve-receiver-runtime":
                arguments.extend(("--cfg", "curve_receiver_witness", "-C", "link-arg=-zstack-size=8388608", "-C", "link-arg=--max-memory=536870912"))
            for name, file in ext.items():
                arguments.extend(("--extern",f"{name}={file}"))
                if linking and file.suffix == ".rmeta":
                    arguments.extend(("--extern", f"{name}={file.with_suffix('.rlib')}"))
            subprocess.run(["/usr/bin/time","-l",*arguments],check=True,timeout=50)
            if linking:
                subprocess.run(["node","node_modules/@bytecodealliance/jco/dist/jco.js","run",str(output),"--","--nocapture"],check=True,timeout=50)
            continue
        if arg in ("ui-constant", "plugin-facade"):
            if arg == "ui-constant":
                crate = "semio_ui_contract"
                source = Path("🧰️framework/🔨️modules/🖱️ui/🧬️contract/🧩️component/🦀️.rs").read_text()
                declaration, = [line for line in source.splitlines() if line.startswith("pub const UI_EXPECTED_VALUE_COMMIT:")]
                additions = []
            else:
                crate = "semio_plugin"
                declaration = "pub use projection::{CapturedJsonSession, CapturedPayloadJsonSource, JsonError, JsonMemberProjection, JsonPaidSessionStep, JsonReadLimits};"
                additions = ["--extern", f"projection={overlays['semio_plugin_decl_projection']}"]
            baseline = next(file for key, file in target_choices.items() if key.startswith(crate+"-") and file.suffix == ".rmeta")
            assert hashlib.sha256(baseline.read_bytes()).hexdigest() == digest_record(baseline)
            check_source = directory / f"{arg}.rs"
            check_source.write_text("pub use baseline::*;\n" + declaration + "\n")
            output = directory / f"lib{crate}.rmeta"
            result = subprocess.run(["rustup", "run", toolchain, "rustc", str(check_source), "--crate-type=rlib", f"--crate-name={crate}", "--edition=2021", "--target=wasm32-wasip2", "--emit=metadata", "-Cmetadata=nest-diagnostic-reexport", "-L", f"dependency={libs}", "-L", f"dependency={directory}", "--extern", f"baseline={baseline}", *additions, "-o", str(output)],timeout=20)
            if result.returncode:
                sys.exit(result.returncode)
            overlays[crate] = output
            continue
        testing = arg in ("run-tests", "model-tests", "3d-run-tests", "mutations-tests", "inferences-tests")
        mono = arg in ("v1-mono", "v1-store-mono")
        owner = "v1" if mono else "run" if arg == "curve-receiver" else arg.removesuffix("-tests") if testing else arg
        manifest = inputs[owner]
        package, edition, version, source, deps = manifest_details(manifest)
        if arg == "v1-store-mono":
            store = (manifest.parent / "../../🪆️subsets/✳️any/🏪️document-store/🦀️.rs").resolve(strict=True)
            source = directory / "store_scope.rs"
            source.write_text("extern crate semio_os_kernel as store;\n"
                              "pub use semio_s_artifact_nest_2d_mut_any::mutations::Nest2dMutation;\n"
                              "pub use semio_s_artifact_nest_2d_schema::schema::snapshot::Nest2dSnapshot;\n"
                              f'#[path = "{store.as_posix()}"] pub mod document_store;\n')
        if arg == "curve-receiver":
            receiver = (source.resolve().parent / "🧭️curve-receiver.rs")
            close = receiver.with_name("♻️curve-receiver-close.rs")
            source = directory / "receiver_check.rs"
            source.write_text("pub use semio_s_artifact_nest_2d_v1::*;\n" + f'#[path = "{receiver}"] pub mod curve_receiver;\n#[path = "{close}"] pub mod curve_receiver_close;\n')
        crate = package.replace("-","_")
        fingerprints = list((target/package).glob(f"*/fingerprint/lib-{crate}.json"))
        assert len(fingerprints) <= 1, (package,fingerprints)
        if fingerprints:
            fingerprint = fingerprints[0]
            cut_reference = fingerprint.parent.parent.name
            cut_meta = fingerprint.parent.parent/"out"/f"lib{crate}-{cut_reference}.rmeta"
            assert hashlib.sha256(cut_meta.read_bytes()).hexdigest() == digest_record(cut_meta)
            closure = dict(json.loads(cut_meta.with_name(cut_meta.name+".semio-deps").read_text())["dependencies"])
            declared_cache_aliases = {d[1] for d in json.loads(fingerprint.read_text())["deps"]}
        else:
            assert arg in ("viewer", "editor"), package
            cut_reference, closure, declared_cache_aliases = "unique cached dependency slots", {}, set()
        ext = []
        if testing:
            deps += "\nserde_json = { workspace = true }"
        for alias, definition in re.findall(r'^(\S+)\s*=\s*(.+)$',deps,re.M):
            if re.search(r'optional\s*=\s*true',definition) and alias.replace("-", "_") not in declared_cache_aliases:
                continue
            if re.search(r'workspace\s*=\s*true',definition):
                workspace_path = attribute(manifest.read_text().split("[",2)[1], "workspace")
                parent = (manifest.parent / workspace_path / "Cargo.toml").read_text()
                section = f"[workspace.dependencies.{alias}]"
                if section in parent:
                    definition = parent.split(section,1)[1].split("\n[",1)[0]
            spec = re.search(r'package\s*=\s*"([^"]+)"',definition)
            dependency = (spec[1] if spec else alias)
            definitions = [*list((target/dependency).glob("*/fingerprint/lib-*.json")),*list((host/dependency).glob("*/fingerprint/lib-*.json"))]
            crate_names = {d.stem.removeprefix("lib-") for d in definitions}
            real = crate_names.pop() if len(crate_names) == 1 else dependency.replace("-","_")
            matches = [key for key in closure if key.rsplit("-",1)[0] == real and key in choices]
            if not matches:
                matches = [key for key in target_choices if key.rsplit("-",1)[0] == real]
                if not matches:
                    matches = [key for key in host_choices if key.rsplit("-",1)[0] == real]
                matches = list({digest_record(choices[key]):key for key in matches}.values())
            baseline_plugin_contract = package.startswith("semio-s-artifact-nest-") and real == "semio_framework_tool_run"
            if real in overlays and not baseline_plugin_contract:
                file = overlays[real]
            else:
                assert len(matches) == 1, (package, alias, matches)
                file = choices[matches[0]]
                actual_digest = digest_record(file)
                assert hashlib.sha256(file.read_bytes()).hexdigest() == actual_digest, file.name
            extern = real if alias == dependency else alias.replace("-", "_")
            if linking and file.parent != directory and file.suffix == ".rlib":
                file = file.with_suffix(".rmeta")
                assert hashlib.sha256(file.read_bytes()).hexdigest() == digest_record(file)
            ext.extend(("--extern",f"{extern}={file}"))
        suffix = ".wasm" if linking and testing else ".rlib" if linking else ".rmeta"
        artifact = directory / (f"{crate}-test{suffix}" if testing else f"lib{crate}{suffix}")
        env = dict(os.environ,CARGO_PKG_NAME=package,CARGO_PKG_VERSION=version,CARGO_MANIFEST_DIR=str(manifest.absolute().parent))
        print(f"Checking {package} against {cut_reference} cache metadata",flush=True)
        name = f"nest_{arg.replace('-', '_')}" if mono else crate
        output = ["-Zno-codegen", f"-Zdump-mono-stats={directory.resolve()}", "-Zdump-mono-stats-format=json"] if mono else ["--emit=link" if linking else "--emit=metadata"]
        if keep_mir and not mono and not linking:
            output.append("-Zalways-encode-mir")
        args = ["rustup","run",toolchain,"rustc",str(source),"--crate-name",name,"--edition",edition,"--test" if testing else "--crate-type=rlib","--target=wasm32-wasip2","-Zthreads=1","-Copt-level=0","-Cdebuginfo=0",*output,"-L",f"dependency={libs}","-L",f"dependency={directory}","-o",str(artifact),*ext]
        result = subprocess.run(["/usr/bin/time","-l",*args],env=env,timeout=50)
        if result.returncode:
            sys.exit(result.returncode)
        if mono:
            items = json.loads((directory / f"{name}.mono_items.json").read_text())
            totals = tuple(sum(item[key] for item in items) for key in ("instantiation_count", "total_estimate"))
            print(f"{arg}: {len(items)} definitions, {totals[0]} instantiations, {totals[1]} aggregate rustc size estimate", flush=True)
            for item in sorted(items, key=lambda item: item["total_estimate"], reverse=True)[:12]:
                print(item["total_estimate"], item["instantiation_count"], item["name"])
        elif not testing:
            overlays[crate]=artifact

with TemporaryDirectory(dir=work,prefix="type-") as directory:
    main(sys.argv[1:] or ["v1", "model", "run"],Path(directory))
