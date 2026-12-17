"""📊 Measure public listing components against one retained compiler archive."""
from hashlib import file_digest
import json
import os
import re
import shutil
from pathlib import Path
from statistics import median
import subprocess
import sys
import tempfile
import tomllib

lane=Path(sys.argv[1]).resolve(strict=True)
basis=Path(sys.argv[2]).resolve(strict=True)
cache=Path(sys.argv[3]).resolve(strict=True)
assert basis.is_relative_to(lane) and basis.with_suffix(".rmeta").is_file()
here=Path(__file__).parent.resolve()
toolchain=Path.home()/".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin"
linker=toolchain/"lib/rustlib/aarch64-apple-darwin/bin/rust-lld"
root=Path.cwd()/".🧬semio/🦑️repo"
def digest(path):
    with path.open("rb") as stream:
        return file_digest(stream,"sha256").hexdigest()
cache_hash=digest(cache)
with tempfile.TemporaryDirectory(dir=here/"🗑️generated",prefix="lp-") as directory:
    work=Path(directory)
    for artifact in lane.glob("*/*/out/*"):
        if artifact.suffix in (".rlib",".rmeta",".dylib",".so",".dll"):
            link=work/artifact.name
            if not link.exists(): link.symlink_to(artifact)
    rustc = toolchain / "bin/rustc"
    compile_flags = [rustc, "--edition=2021", "-Zunstable-options", "-Clinker-flavor=darwin-lld",
                     f"-Clinker={linker}", "-L", f"dependency={work}"]
    env = {**os.environ, "TMPDIR": str(work), "SDKROOT": "/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk"}
    env.pop("SEMIO_LISTING_PROFILE_CACHE", None)
    comparison = "--compare-live" in sys.argv[4:]
    archives = {"frozen": basis}
    if comparison:
        manifest = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎫️tickets/📦️packages/🦀️rust/Cargo.toml")
        package = tomllib.loads(manifest.read_text())
        metadata = subprocess.check_output([rustc, "-Zls=root", basis.with_suffix(".rmeta")], text=True, env=env)
        core = "semio-framework-repo-tickets-core"
        core_manifest = (manifest.parent / package["dependencies"][core]["path"] / "Cargo.toml").resolve(strict=True)
        built = {}
        def compile_library(file):
            data = tomllib.loads(file.read_text())
            name = data["package"]["name"]
            crate = name.replace("-", "_")
            external = []
            for dependency in data["dependencies"]:
                target = dependency.replace("-", "_")
                if dependency in built:
                    libraries = [built[dependency]]
                else:
                    identity, = set(re.findall(rf"^\d+ {target}-(\S+) hash ", metadata, re.MULTILINE))
                    libraries = [(work / f"lib{target}-{identity}{extension}").resolve(strict=True) for extension in (".rmeta", ".rlib")]
                for library in libraries:
                    external.extend(("--extern", f"{target}={library}"))
            archive = work / f"lib{crate}-live.rlib"
            source = (file.parent / data["lib"]["path"]).resolve(strict=True)
            subprocess.run([*compile_flags, "--crate-name", crate, "--crate-type=rlib", "-Copt-level=3",
                            "-Ccodegen-units=1", "-Cmetadata=ticket-current-profile", *external, source, "-o", archive],
                           env={**env, "CARGO_MANIFEST_DIR": str(file.parent)}, check=True)
            built[name] = archive
            return archive
        compile_library(core_manifest)
        archives["live"] = compile_library(manifest.resolve(strict=True))
    scenarios = {}
    warmed = comparison or "--warm-copy" in sys.argv[4:]
    for label, archive in archives.items():
        binary = work / f"probe-{label}"
        selector = ["--cfg", "live_store"] if label == "live" else []
        external = []
        for record in (archive.with_suffix(".rmeta"), archive):
            if record.is_file():
                external.extend(("--extern", f"semio_framework_repo_tickets={record}"))
        subprocess.run([*compile_flags, "-Copt-level=2", *selector, *external, here/"listing-index-profile.rs", "-o", binary],
                       env=env, check=True)
        selected = cache
        settings = env.copy()
        if warmed:
            selected = work / f"index-{label}.json"
            shutil.copyfile(cache, selected)
            settings["SEMIO_LISTING_PROFILE_CACHE"] = str(selected)
            subprocess.run([binary, root, selected, "tickets"], stdout=subprocess.DEVNULL, check=True, timeout=15, env=settings)
        scenarios[label] = (binary, selected, settings)
    def observe(label, workload):
        binary, selected, settings = scenarios[label]
        reply = subprocess.run([binary, root, selected, workload], capture_output=True, encoding="utf-8",
                               check=True, timeout=15, env=settings)
        header, *rows = (line.split("\t") for line in reply.stdout.splitlines())
        assert header[0] == workload and int(header[1]) > 0
        return int(header[1]), float(header[2]), int(header[3]), {name: (int(calls), float(ms)) for name, calls, ms in rows}
    for workload in ("tickets", "interactions"):
        samples = {label: [] for label in scenarios}
        for iteration in range(9 if comparison else 7):
            labels = list(scenarios)
            for label in (labels if iteration % 2 == 0 else reversed(labels)):
                samples[label].append(observe(label, workload))
        for label, results in samples.items():
            operations = {key: {"count_median": median(row[3][key][0] for row in results),
                                "summed_ms_median": round(median(row[3][key][1] for row in results), 2)} for key in results[0][3]}
            print(json.dumps({"workload": workload, "source": label, "measurement": "warm-copy" if warmed else "read-only-live",
                              "rows": sorted({row[0] for row in results}), "wall_ms_median": round(median(row[1] for row in results), 2),
                              "repair_attempt_samples": sum(row[2] != 0 for row in results), "operations": operations}), flush=True)
print(json.dumps({"same_index_bytes":digest(cache)==cache_hash,"managed_ticket_archive":basis.name}))
