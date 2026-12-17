"""Qualify a held frozen bundle, or sign a fixture from an already built frontend."""

from argparse import ArgumentParser
from functools import partial
from hashlib import file_digest
from re import fullmatch
from json import loads
from os import environ
from pathlib import Path
from shutil import copy2, rmtree
from subprocess import check_output, run
from tempfile import mkdtemp, TemporaryDirectory
import sys

sys.dont_write_bytecode = True
from private_pinned_rust import pinned_driver_compiler

ticket = Path(__file__).resolve().parent
parser = ArgumentParser()
parser.add_argument("release_dependencies", type=lambda value: Path(value).resolve(strict=True))
kind = parser.add_mutually_exclusive_group(required=True)
kind.add_argument("--bundle", type=lambda value: Path(value).resolve(strict=True))
kind.add_argument("--fixture-frontend", type=lambda value: Path(value).resolve(strict=True))
kind.add_argument("--prepare-driver", action="store_true")
parser.add_argument("--link-sdk", type=lambda value: Path(value).resolve(strict=True))
parser.add_argument("--expected-source")
parser.add_argument("--producer-run")
parser.add_argument("--expected-receipt")
parser.add_argument("--archive-evidence-sha256")
parser.add_argument("--language", choices=("en", "de"), required=True)
args = parser.parse_args()
if args.link_sdk is not None and sys.platform != "darwin":
    parser.error("--link-sdk selects the installed macOS SDK for cached LLVM release objects")
snapshot_marker = args.release_dependencies.parents[1] / "semio-snapshot-root.json"
snapshot = None
authenticated = []
retained = None
if args.archive_evidence_sha256 is not None:
    base = args.release_dependencies.parent
    evidence = base / "evidence.json"
    if (
        args.producer_run is None or base.parent != ticket / "🗑️generated"
        or not base.name.startswith("ia-") or args.release_dependencies.name != "files"
        or not fullmatch(r"[a-f0-9]{64}", args.archive_evidence_sha256)
        or evidence.resolve(strict=True) != evidence
    ):
        parser.error("Exact ticket-owned installer archive evidence required")
    with evidence.open("rb") as stream:
        if file_digest(stream, "sha256").hexdigest() != args.archive_evidence_sha256:
            parser.error("Retained installer archive evidence changed")
    retained = loads(evidence.read_text())
    if retained["version"] != 1 or retained["producer"] != args.producer_run or retained["sourceDigest"] != args.expected_source:
        parser.error("Retained archive producer or source identity changed")
    marker = args.release_dependencies / ".semio-artifact.json"
    if marker.resolve(strict=True) != marker:
        parser.error("Physical compiler archive publication marker required")
    published = loads(marker.read_text())
    if (
        set(retained["files"]) | {marker.name} != {p.name for p in args.release_dependencies.iterdir()}
        or published.get("version") != 1 or published.get("owner") != "qualification:exact-installer-archives"
        or sorted(published.get("files", [])) != sorted(retained["files"])
    ):
        parser.error("Retained archive publication roster changed")
    for name, digest in retained["files"].items():
        file = args.release_dependencies / name
        if file.parent != args.release_dependencies or file.resolve(strict=True) != file or not file.is_file():
            parser.error("Physical unaliased installer archive required")
        with file.open("rb") as stream:
            if file_digest(stream, "sha256").hexdigest() != digest:
                parser.error("Retained installer archive bytes changed")
if args.producer_run is not None:
    if not args.prepare_driver or not args.expected_source or not args.expected_receipt or not fullmatch(
        r"[0-9]{8}T[0-9]{9}Z-[0-9]+-[a-z0-9]+", args.producer_run
    ):
        parser.error("Exact driver preparation requires a terminal producer run, source and release receipt")
    run_root = Path.cwd() / ".cache/f/runs" / args.producer_run
    if run_root.resolve(strict=True) != run_root:
        parser.error("Physical terminal producer run required")
    state = loads((run_root / "run.json").read_text())
    if state.get("id") != args.producer_run or state.get("state") != "finished" or state.get("exitCode") != 0:
        parser.error("Successful terminal producer run required")
    module = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧬️generation")
    manifest = module / "📦️packages/🦀️rust/Cargo.toml"
    handoffs = []
    sources = set()
    with (run_root / "output.log").open() as report:
        for line in report:
            if line.startswith('{"kind":"semio-private-frozen-release",'):
                handoffs.append(loads(line))
            if not line.startswith('{"reason":"compiler-artifact"') or '"name":"semio_framework_repo_installation"' not in line:
                continue
            row = loads(line)
            if row["target"]["name"] != "semio_framework_repo_installation":
                continue
            actual = Path(row["manifest_path"])
            if tuple(actual.parts[-len(manifest.parts):]) != manifest.parts or actual.resolve(strict=True) != actual:
                parser.error("Installation artifact did not come from the physical frozen manifest")
            source = actual.parents[len(manifest.parts)-1]
            sources.add(source)
            for name in row["filenames"]:
                artifact = Path(name)
                if retained is None:
                    artifact.relative_to(args.release_dependencies / "semio-framework-repo-installation")
                    if artifact.resolve(strict=True) != artifact or not artifact.is_file():
                        parser.error("Physical terminal installation archive required")
                elif artifact.name in retained["files"]:
                    lane = Path.cwd() / ".cache/b/r/m/u/l" / ("q" + retained["product"][:6])
                    artifact.relative_to(lane / "release/build/semio-framework-repo-installation")
                    artifact = args.release_dependencies / artifact.name
                else:
                    continue
                if artifact.suffix == ".rmeta" and artifact.with_suffix(".rlib").is_file():
                    authenticated.append(artifact)
    if len(handoffs) != 1 or len(sources) != 1 or not authenticated:
        parser.error("One exact terminal frozen handoff and installation source are required")
    snapshot, = sources
    if retained is not None and (
        str(snapshot) != retained["source"] or {p.name for p in authenticated} != {retained["installation"]}
    ):
        parser.error("Terminal compiler artifact did not bind the retained installer metadata")
    release = Path(handoffs[0]["receipt"]["path"])
    release.relative_to(ticket / "🗑️generated")
    if release.resolve(strict=True) != release or handoffs[0]["receipt"]["sha256"] != args.expected_receipt:
        parser.error("Producer release receipt identity changed")
    with release.open("rb") as stream:
        if file_digest(stream, "sha256").hexdigest() != args.expected_receipt:
            parser.error("Producer release receipt bytes changed")
    if loads(release.read_text())["source"] != args.expected_source:
        parser.error("The producer receipt does not identify the expected frozen source")
elif args.expected_receipt is not None:
    parser.error("A producer run is required with an expected release receipt")
elif snapshot_marker.is_file():
    snapshot = Path(loads(snapshot_marker.read_text())["root"]).resolve(strict=True)
if args.expected_source is not None:
    if snapshot is None or loads((snapshot / ".snapshot.json").read_text())["digest"] != args.expected_source:
        parser.error("The compiler lane does not identify the expected frozen source")
    if args.bundle and loads((args.bundle / "release-source.json").read_text())["source"] != args.expected_source:
        parser.error("The signed bundle does not identify the expected frozen source")

proof = ticket / "dispatcher-link-proof.py"
source, separator, _ = proof.read_text().partition("installed = rustc(")
assert separator
with TemporaryDirectory(prefix="it-link-", dir=ticket / "🗑️generated") as directory:
    sys.argv = [str(proof), str(args.release_dependencies), directory]
    parts = {"retained_flat": retained is not None}
    exec(compile(source, str(proof), "exec"), parts)
    output = Path(directory)
    compile_rust = parts["rustc"]
    installer = parts["installer"]
    if snapshot is not None:
        installer = (snapshot / installer.relative_to(Path.cwd())).resolve(strict=True)
        installer.relative_to(snapshot)
    installer_flags = parts["installer_flags"]
    if args.expected_source is not None:
        names = ("semio_framework_schema_validator", "serde_json", "semio_framework_hash")
        archives = args.release_dependencies / "semio-framework-repo-installation"
        candidates = authenticated or [
            path for path in archives.glob("*/out/lib*.rmeta") if path.with_suffix(".rlib").is_file()
        ]
        observed = {tuple(sorted(key for key in parts["dependencies"](path)
                                 if any(key.startswith(name + "-") for name in names)))
                    for path in candidates}
        if len(observed) != 1:
            raise RuntimeError("One exact compiled installation dependency set is required")
        identifiers, = observed
        if retained is not None and tuple(retained["direct"]) != identifiers:
            raise RuntimeError("The direct installer dependency tuple changed")
        if len(identifiers) != len(names):
            raise RuntimeError("The installation dependency receipt is incomplete")
        installer_flags = []
        for name in names:
            key, = (key for key in identifiers if key.startswith(name + "-"))
            archive = parts["by_name"][key]
            if not archive.with_suffix(".rlib").is_file():
                raise RuntimeError("The exact installation dependency archive is unavailable")
            if authenticated:
                for output in (archive, archive.with_suffix(".rlib")):
                    evidence = loads(output.with_name(output.name + ".semio-key").read_text())
                    with output.open("rb") as stream:
                        if file_digest(stream, "sha256").hexdigest() != evidence["sha256"]:
                            raise RuntimeError("The exact installation dependency archive changed")
            installer_flags.extend(parts["split"](name, archive))
    link_flags = []
    if args.link_sdk is not None:
        env = {**environ, "SDKROOT": str(args.link_sdk)}
        if retained is not None:
            linker, parts["run"] = pinned_driver_compiler(retained, env)
        else:
            libdir = Path(check_output(["repo", "tools", "exec", "--light", "rustc", "--", "--print", "target-libdir"], text=True, env=env).strip())
            linker = (libdir.parent / "bin" / "rust-lld").resolve(strict=True)
            parts["run"] = partial(run, env=env)
        link_flags = ["-Z", "unstable-options", "-C", f"linker={linker}", "-C", "linker-flavor=darwin-lld"]
    tests = compile_rust("semio_framework_repo_installation", installer, output / "tests",
                         ["--test", *link_flags, *installer_flags])
    if args.prepare_driver:
        retained = Path(mkdtemp(prefix="install-", dir=ticket / "🗑️generated"))
        target = retained / tests.name
        try:
            copy2(tests, target)
            identity = "dispatch::attestation_tests::private_release_install_driver"
            listing = check_output([target, "--list", "--exact", identity], text=True)
            if identity + ": test" not in listing.splitlines():
                raise RuntimeError("The exact private installation driver was not produced")
        except BaseException:
            rmtree(retained)
            raise
        print(target, flush=True)
        sys.exit(0)
    if args.bundle:
        operation = ["--bundle", str(args.bundle)]
    else:
        compile_more = proof.read_text().split("for name, strip in", 1)[0].split(separator, 1)[1]
        exec(compile(separator + compile_more, str(proof), "exec"), parts)
        thin = compile_rust("repo_dispatch", parts["dispatcher"], output / "thin", parts["flags"])
        operation = ["--fixture", str(args.fixture_frontend), str(thin)]
    run(["repo", "tools", "exec", "--light", "bun", "--", str(ticket / "private-frozen-install.ts"),
         *operation, str(tests), "--language=" + args.language], check=True)
