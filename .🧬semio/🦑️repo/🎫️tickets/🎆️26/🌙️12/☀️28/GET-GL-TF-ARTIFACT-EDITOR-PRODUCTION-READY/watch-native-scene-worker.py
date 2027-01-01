"""🛰️ Submit focused glTF tests when a matching fleet worker is ready."""
import argparse
import base64
import binascii
import hashlib
import json
import os
import subprocess
import time
import tomllib
from pathlib import Path


def repo_json(*arguments):
    result = subprocess.run(["repo", *arguments], capture_output=True, text=True, encoding="utf-8", timeout=45)
    if result.returncode:
        raise RuntimeError(result.stderr.strip() or f"repo exited with status {result.returncode}")
    return json.loads(result.stdout)


def worker_admission(entry):
    """🪪️ Use the execution runner's explicit admission state and headroom."""
    execution = entry.get("execution") or {}
    if execution.get("state") == "idle" and execution.get("headroom") is True:
        return "ready"
    return f"{entry['state']}/{execution.get('state', 'no runner')}"


def worker_state(worker):
    status = repo_json("fleet", "status", "--section=hosts", f"--origin={worker}", "--language=en", "--json")
    entry = next((row for row in status["workers"] if row["origin"] == worker), None)
    return worker_admission(entry) if entry is not None else "missing"


def eligible_workers():
    """🧭️ Rank live Darwin runners, with room, by reported available memory."""
    status = repo_json("fleet", "status", "--section=hosts", "--limit=200", "--language=en", "--json")
    candidates = [
        row for row in status["workers"]
        if row.get("platform") == "darwin" and row.get("state") in {"busy", "free"} and worker_admission(row) == "ready"
    ]
    return [row["origin"] for row in sorted(candidates, key=lambda row: (
        -(row.get("memory") or {}).get("availableMegabytes", 0), row["origin"],
    ))]


def compare_mesh_rows(paths, rows, rest):
    """🧮 Compare every requested regular file with its authenticated mesh response."""
    requested = set(paths)
    if len(requested) != len(paths) or not isinstance(rows, list) or not isinstance(rest, list):
        raise ValueError("Invalid mesh read response")
    remote = {}
    for row in rows:
        if not isinstance(row, dict) or not isinstance(row.get("path"), str) or row["path"] not in requested or row["path"] in remote:
            raise ValueError("Unexpected or duplicate mesh read path")
        remote[row["path"]] = row
    if any(not isinstance(path, str) or path not in requested or path in remote for path in rest) or len(set(rest)) != len(rest):
        raise ValueError("Invalid mesh read remainder")
    differences = []
    for path in paths:
        row = remote.get(path, {})
        local = Path(path)
        try:
            if not local.is_file() or "error" in row:
                raise ValueError("Missing or non-file source")
            content = base64.b64decode(row["base64"], validate=True)
            if type(row["bytes"]) is not int or row["bytes"] != len(content) or row["sha256"] != hashlib.sha256(content).hexdigest():
                raise ValueError("Invalid mesh read content")
            if local.read_bytes() != content:
                raise ValueError("Different source")
        except (OSError, KeyError, TypeError, ValueError, binascii.Error):
            differences.append(path)
    return differences


def mismatches(worker, paths):
    differences = []
    for start in range(0, len(paths), 12):
        batch = paths[start:start + 12]
        result = repo_json(
            "fleet", "mesh", "call", worker, "read",
            "--input=" + json.dumps({"paths": batch}, ensure_ascii=False), "--language=en", "--json",
        )
        if result.get("ok") is not True:
            raise RuntimeError("The authenticated worker source read was refused")
        payload = result["result"]
        differences.extend(compare_mesh_rows(batch, payload["rows"], payload["rest"]))
    return differences


def cargo_integration_paths(manifest):
    """🧩️ Follow the explicitly registered Cargo test entry points."""
    with manifest.open("rb") as stream:
        targets = tomllib.load(stream).get("test", [])
    return [Path(os.path.normpath(manifest.parent / target["path"])) for target in targets]


def editor_integration_paths(root):
    """🏷️ Resolve the integration targets declared by the glTF editor."""
    return cargo_integration_paths(root / "✏️editor" / "📦️packages" / "🦀️rust" / "Cargo.toml")


def native_suite(root, suite):
    """🔬️ Keep each placed test tied to the source files examined by the watcher."""
    if suite == "focused":
        _, package_paths = native_suite(root, "package")
        _, editor_paths = native_suite(root, "editor")
        _, viewer_paths = native_suite(root, "viewer")
        _, pack_paths = native_suite(root, "pack")
        scene_tests, scene_paths = native_suite(root, "scene")
        scene = root / "🚪️io" / "🎬️scene-assembly"
        package = scene / "📦️package"
        retained = root / "✏️editor" / "🎞️retained-import"
        thumbnail = root / "👁️viewer" / "🧩️surface" / "🖼️thumbnail"
        snapshot_package = root / "🧬️schema" / "📸️snapshot" / "📦️packages" / "🦀️rust"
        canonical = Path("🧰️framework/🔨️modules/🎒️pack/🔤️json")
        canonical_entry = canonical / "🧪️tests" / "🥣️companion" / "🎯️tree" / "🦀️.rs"
        retained_uri = root / "🧬️schema" / "📸️snapshot" / "🧳️snapshot-root" / "🌐️retained-uri"
        retained_projection = Path("🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🔗️projection")
        schema_manifest = root / "🚪️io" / "📝️text" / "📸️snapshot" / "🧪️serde-oracle" / "📦️packages" / "🦀️rust" / "Cargo.toml"
        production_import_tests = root / "✏️editor" / "🎮️commands" / "📥️import" / "🧪️tests" / "🔬️unit"
        tests = [
            *scene_tests,
            snapshot_package / "🦀️.rs",
            retained_uri / "🧪️tests" / "nested-alias.rs",
            *cargo_integration_paths(snapshot_package / "Cargo.toml"),
            canonical_entry,
            production_import_tests / "🦀️.rs",
            *cargo_integration_paths(schema_manifest),
            package / "🧵️intake" / "direct-member-tests.rs",
            package / "🧵️intake" / "🧭️preflight" / "source-set-tests.rs",
            package / "🎞️range-read" / "image-uri-tests.rs",
            package / "🪟️glb-layout" / "root-layout-tests.rs",
            retained / "👷️file-work" / "🧪️tests" / "🦀️.rs",
            retained / "archive-opaque-tests.rs",
            root / "✏️editor" / "🎮️commands" / "🧪️tests" / "🔬️unit" / "🦀️.rs",
            root / "✏️editor" / "🧪️tests" / "🔬️unit" / "🦀️.rs",
            thumbnail / "🧪️tests" / "🔬️unit" / "🦀️.rs",
            root / "👁️viewer" / "🧩️surface" / "👓️view" / "🧪️tests" / "🔬️unit" / "🦀️.rs",
            root / "👁️viewer" / "🧩️surface" / "🪟️viewport" / "🧪️tests" / "🔬️unit" / "🦀️.rs",
            root / "🚪️io" / "💾️binary" / "📸️snapshot" / "📦️pack" / "borrowed-integration.rs",
            root / "🚪️io" / "💾️binary" / "📸️snapshot" / "📦️pack" / "borrowed-project-tests.rs",
            root / "🚪️io" / "🪶️sqlite" / "📸️snapshot" / "🧪️tests" / "🦀️.rs",
            root / "🧬️schema" / "🔺️diff" / "🧪️tests" / "🔬️handcrafted-diff-codec" / "🦀️.rs",
            root / "🧬️schema" / "🧬️mutations" / "🧩️composite" / "🧪️tests" / "🔬️unit" / "🦀️.rs",
            root / "🧬️schema" / "🧬️mutations" / "🧪️tests" / "📜️facet-conformance" / "🦀️.rs",
            *editor_integration_paths(root),
        ]
        catalogue = root / "🧬️schema" / "📸️snapshot" / "🧳️snapshot-root"
        catalogue_paths = [(catalogue / name).as_posix() for name in ("🦀️.rs", "root-catalogue.rs", "root-catalogue-tests.rs", "root-catalogue.json")]
        snapshot = root / "🧬️schema" / "📸️snapshot"
        provenance_paths = [
            (root / "✏️editor" / "🎮️commands" / "🦀️.rs").as_posix(),
            (root / "👁️viewer" / "🧩️surface" / "🚨️faults" / "🦀️.rs").as_posix(),
            (root / "🧬️schema" / "🧬️mutations" / "🦀️.rs").as_posix(),
            *(path.as_posix() for path in sorted((root / "🧬️schema" / "🧬️mutations" / "🧪️tests" / "📜️facet-conformance" / "🧫️fixtures").glob("*.semio"))),
            *(path.as_posix() for path in sorted((root / "📚️examples" / "🌱️metabolism" / "🖼️assets").glob("*.semio"))),
            (root / "🧬️schema" / "🧬️mutations" / "📃️document" / "🧩️omitted-glb" / "🦀️.rs").as_posix(),
            *(path.as_posix() for path in sorted(snapshot.glob("*.json"))),
            *(test.as_posix() for test in tests),
        ]
        canonical_paths = [canonical / "🛫️encode" / lane / path
                           for lane in ["🔤️text", "🧭️tree"]
                           for path in ["🦀️.rs", "🧪️tests/🦀️.rs"]]
        canonical_paths.append(canonical / "🛫️encode" / "🔤️text" / "🧪️tests" / "🧫️fixtures" / "prefixed-octets.json")
        export_component = root / "🚪️io" / "📤️export"
        export_paths = sorted(path for path in export_component.rglob("*") if path.suffix in {".rs", ".json"})
        source_uri_paths = [*(root / "🚪️io" / "🧵️json-source").rglob("*.rs"),
                            *(root / "🚪️io" / "🧵️json-source").rglob("*.json"),
                            *(root / "🚪️io" / "📡️data-uri").rglob("*.rs")]
        codec_paths = [schema_manifest, snapshot_package / "Cargo.toml", root.parents[1] / "📦️packages" / "🦀️rust" / "🦀️.rs",
                       *canonical_paths, *sorted(source_uri_paths), *export_paths,
                       *sorted(path for path in retained_uri.rglob("*") if path.suffix in {".rs", ".json"}),
                       retained_projection / "🦀️.rs", retained_projection / "retirement.rs",
                       root / "🚪️io" / "🗜️meshopt" / "🦀️.rs",
                       scene / "🧪️tests" / "🧫️fixtures" / "meshopt-fallback.json",
                       *sorted(production_import_tests.glob("*.json"))]
        paths = package_paths + editor_paths + viewer_paths + pack_paths + scene_paths + catalogue_paths + provenance_paths
        paths.extend(path.as_posix() for path in codec_paths)
        return list(dict.fromkeys(tests)), list(dict.fromkeys(paths))
    if suite == "all":
        package_tests, package_paths = native_suite(root, "package")
        scene_tests, scene_paths = native_suite(root, "scene")
        editor_tests, editor_paths = native_suite(root, "editor")
        pack_tests, pack_paths = native_suite(root, "pack")
        viewer_tests, viewer_paths = native_suite(root, "viewer")
        return package_tests + scene_tests + editor_tests + pack_tests + viewer_tests, list(dict.fromkeys(package_paths + scene_paths + editor_paths + pack_paths + viewer_paths))
    io = root / "🚪️io"
    scene = io / "🎬️scene-assembly"
    plugin = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin")
    media = plugin / "📜️declaration" / "🎞️media"
    ingress = media / "📥️original-media" / "📦️packages" / "🦀️rust"
    dependencies = [
        root.parents[3] / "Cargo.lock",
        root / "🚪️io" / "📝️text" / "📸️snapshot" / "🧪️serde-oracle" / "📦️packages" / "🦀️rust" / "Cargo.toml",
        plugin / "📬️completion" / "♻️effects" / "🦀️.rs",
        plugin / "🦀️.rs", media / "🦀️.rs", media / "📤️prepared-download.rs",
        media / "📦️packages" / "🦀️rust" / "Cargo.toml",
        ingress / "Cargo.toml", ingress / "🦀️.rs",
        Path("🧰️framework/🔨️modules/🎠️kernel/🦀️.rs"),
    ]
    if suite == "package":
        package = scene / "📦️package"
        intake = package / "🧵️intake"
        preflight = intake / "🧭️preflight"
        policy = package / "🎯️root-policy"
        range_read = package / "🎞️range-read"
        glb = package / "🪟️glb-layout"
        codec_tests = io / "📥️import" / "🧪️tests"
        tests = [
            codec_tests / "🦀️.rs", intake / "🧪️tests" / "🦀️.rs", preflight / "🧪️tests" / "🦀️.rs", policy / "🧪️tests" / "🦀️.rs",
            intake / "direct-member-tests.rs", preflight / "source-set-tests.rs",
            range_read / "🧪️tests" / "🦀️.rs", range_read / "range-copy-tests.rs",
            range_read / "image-uri-tests.rs",
            glb / "root-layout-tests.rs",
            package / "uri-key-tests.rs",
        ]
        paths = [
            io / "🦀️.rs", scene / "🦀️.rs", package / "🦀️.rs", intake / "🦀️.rs",
            io / "📡️data-uri" / "🦀️.rs", io / "📥️import" / "🦀️.rs",
            io / "📥️import" / "📏️glb-layout" / "🦀️.rs",
            io / "view-admission.rs", Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/asset-version.rs'), *sorted(codec_tests.glob("*.json")),
            *sorted((io / "📤️export").glob("*.rs")),
            range_read / "🦀️.rs", range_read / "range-copy.rs", range_read / "🧪️tests" / "cases.json",
            range_read / "image-uri.rs", range_read / "image-uri-cases.json",
            preflight / "🦀️.rs", preflight / "root-wire.rs", preflight / "root-format.rs", preflight / "source-archive.rs",
            preflight / "root-glb.rs", preflight / "root-bin.rs", preflight / "resource-index.rs",
            *(intake / name for name in ("direct-member.rs", "direct-member-cases.json")),
            *(preflight / name for name in ("source-set.rs", "source-set-cases.json")),
            preflight / "root-directory.rs", preflight / "resource-lookup.rs", preflight / "buffer-transfer.rs",
            preflight / "image-transfer.rs",
            package / "uri-key.rs", package / "uri-key-cases.json",
            glb / "🦀️.rs", glb / "root-layout.rs", glb / "root-layout-fixture.json",
            intake / "🗂️collection" / "🦀️.rs", intake / "🔑️index" / "🦀️.rs",
            intake / "📍️path" / "🧺️scratch" / "🦀️.rs", intake / "🧺️source" / "🦀️.rs",
            policy / "🦀️.rs", policy / "selector.rs",
            policy / "🧪️tests" / "cases.json", intake / "🧪️tests" / "collection.json",
            preflight / "🧪️tests" / "multi.json",
        ]
    elif suite == "editor":
        editor = root / "✏️editor"
        retained = editor / "🎞️retained-import"
        wire = retained / "🧾️wire-receive"
        file_work = retained / "👷️file-work"
        command = retained / "📥️command-input"
        transaction = retained / "🧵️file-transaction"
        pending = retained / "🗃️pending"
        editor_unit = editor / "🧪️tests" / "🔬️unit"
        bridge_law = Path('🧰️framework/🔨️modules/🎒️pack/🔤️json/🧪️tests/🔬️unit/🌉️value-bridge-and-macro-laws/🦀️.rs')
        tests = [editor_unit / "🦀️.rs", bridge_law, file_work / "🧪️tests" / "🦀️.rs", wire / "🧪️tests" / "🦀️.rs",
                 command / "🧪️tests" / "🦀️.rs", transaction / "🧪️tests" / "🦀️.rs", pending / "🧪️tests" / "🦀️.rs",
                 *sorted(transaction.rglob("mode-tests.rs")), *sorted(retained.glob("*-tests.rs")), *editor_integration_paths(root)]
        composite = root / "🧬️schema" / "🧬️mutations" / "🧩️composite"
        integration_fixtures = [fixture for target in editor_integration_paths(root)
                                for fixture in sorted(target.parent.rglob("*.json"))]
        paths = [editor / "🦀️.rs", *sorted(editor_unit.glob("*.json")), *integration_fixtures,
                 Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🧬️schema/📸️snapshot/📷️cameras/🦀️.rs'), Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🧬️schema/📸️snapshot/🧵️source-form-and-json/🦀️.rs'), Path('🧰️framework/🔨️modules/🎒️pack/🔤️json/🧪️tests/🔬️unit/🌉️value-bridge-and-macro-laws/📄️wide-object.json'),
                 Path('🧰️framework/🔨️modules/🎒️pack/🔤️json/🌉️dsl-value-bridge/🦀️.rs'), Path('✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/🧾️payload-wire/🦀️.rs'), Path('🧰️framework/🔨️modules/🎒️pack/🔤️json/🧪️tests/🔬️unit/🌉️value-bridge-and-macro-laws/📄️owned-bridge.json'),
                 Path('🧰️framework/🔨️modules/🎒️pack/🔤️json/✍️text-writer/🦀️.rs'), Path('✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/🦀️.rs'),
                 *sorted(retained.glob("*.rs")), *sorted(retained.glob("*.json")), *sorted((io / "📤️export").glob("*.rs")),
                 *sorted(composite.glob("*.rs")), *sorted((composite / "🔀️append").rglob("*.rs")),
                 *sorted((composite / "🎞️animation").glob("*.json")),
                 file_work / "🦀️.rs", file_work / "🧪️tests" / "🦀️.rs", *sorted((file_work / "🧪️tests").glob("*.json")),
                 command / "🦀️.rs", transaction / "🦀️.rs", *sorted((transaction / "🧪️tests").glob("*.json")),
                 pending / "🦀️.rs", *sorted((pending / "🧪️tests").glob("*.json")),
                 editor / "🎮️commands" / "📥️import" / "🦀️.rs",
                 retained / "📤️snapshot-publication" / "🦀️.rs",
                 retained / "🧺️direct-resources" / "🦀️.rs",
                 retained / "🧪️tests" / "fixture.json",
                 wire / "🦀️.rs", *sorted((wire / "🧪️tests").glob("*.json")), wire / "🧪️tests" / "archive-root-directory.rs",
                 editor / "📦️packages" / "🦀️rust" / "Cargo.toml"]
    elif suite == "viewer":
        viewer = root / "👁️viewer"
        surface = viewer / "🧩️surface"
        view = surface / "👓️view"
        panels = surface / "🌲️panels"
        thumbnail = surface / "🖼️thumbnail"
        thumbnail_tests = thumbnail / "🧪️tests" / "🔬️unit"
        tests = [view / "🧪️tests" / "🔬️unit" / "🦀️.rs", surface / "🪟️viewport" / "🧪️tests" / "🔬️unit" / "🦀️.rs", panels / "🦀️.rs", thumbnail_tests / "🦀️.rs"]
        paths = [
            thumbnail / "🦀️.rs", *sorted(thumbnail_tests.glob("*.json")),
            root / "✏️editor" / "📌️panels" / "🔍️inspection" / "🦀️.rs",
            surface / "🎚️config" / "🦀️.rs", surface / "🪟️viewport" / "🦀️.rs", view / "🦀️.rs",
            surface / "🗃️cache" / "🦀️.rs",
            *sorted((view / "🧫️fixtures").glob("*.json")), *sorted((panels / "🧪️tests").glob("*.json")),
            viewer / "📦️packages" / "🦀️rust" / "Cargo.toml",
        ]
    elif suite == "pack":
        pack = io / "💾️binary" / "📸️snapshot" / "📦️pack"
        tests = [pack / "borrowed-integration.rs", pack / "borrowed-project-tests.rs"]
        paths = sorted(pack.glob("*.rs")) + sorted(pack.glob("*.json")) + [root / "🧬️schema" / "📸️snapshot" / "🧳️snapshot-root" / "📦️packages" / "🦀️rust" / "Cargo.toml"]
    else:
        model_manifest = root / "🧬️schema" / "📦️packages" / "🦀️rust" / "Cargo.toml"
        tests = [scene / "🧪️tests" / "🔬️unit" / "🦀️.rs", *cargo_integration_paths(model_manifest)]
        paths = [
            model_manifest, io / "🦀️.rs", scene / "🦀️.rs", scene / "✅️validate" / "🦀️.rs", scene / "🧵️body" / "🦀️.rs",
            scene / "gpu-instancing.rs", scene / "🧱️types" / "🦀️.rs",
            *(scene / "🧪️tests" / "🔬️unit" / name for name in ("private.rs", "support.rs", "shared-camera.json")),
            *(scene / "🧪️tests" / "🧫️fixtures" / name
              for name in ("assembly.json", "meshopt.json", "meshopt-budget.json", "meshopt-render-key.json", "draco-render-key.json", "gpu-instancing.json", "material-light.gltf")),
        ]
    return tests, list(dict.fromkeys(path.as_posix() for path in [*paths, *tests, *dependencies]))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("worker")
    parser.add_argument("gltf_root", type=Path)
    parser.add_argument("--suite", choices=["scene", "package", "editor", "pack", "viewer", "all", "focused"], default="scene")
    parser.add_argument("--wait", type=int, default=1200)
    parser.add_argument("--after-log", type=Path, help="Wait for the given supervisor run to end before dispatching")
    parser.add_argument("--check", action="store_true", help="Inspect admission and file bytes without dispatching")
    args = parser.parse_args()
    deadline = time.monotonic() + args.wait
    previous = None
    if args.after_log and not args.check:
        with args.after_log.open(encoding="utf-8", errors="replace") as stream:
            first = stream.readline().split()
        if len(first) < 2 or first[0] != "Run":
            parser.error("--after-log must start with the repo supervisor run ID")
        run_id = first[1].removesuffix(":")
        marker = f"Run {run_id} ended with exit code ".encode()
        print(f"Waiting for prior native run {run_id} before dispatching", flush=True)
        while True:
            with args.after_log.open("rb") as stream:
                stream.seek(max(0, args.after_log.stat().st_size - 65536))
                if any(row.startswith(marker) for row in stream.read().splitlines()):
                    break
            remaining = deadline - time.monotonic()
            if remaining <= 0:
                print("The prior native run did not end before the observation deadline", flush=True)
                return 2
            time.sleep(min(30, remaining))
    while True:
        reports = []
        try:
            candidates = [(worker, "ready") for worker in eligible_workers()] if args.worker == "auto" else [(args.worker, worker_state(args.worker))]
            if not candidates:
                reports.append({"worker": "auto", "admission": "no eligible runner", "sourceDifferences": None})
            for worker, state in candidates:
                try:
                    differences = None
                    if state == "ready" or args.check:
                        tests, paths = native_suite(args.gltf_root, args.suite)
                        differences = mismatches(worker, paths)
                    report = {"worker": worker, "admission": state, "sourceDifferences": differences}
                except (OSError, RuntimeError, subprocess.TimeoutExpired, ValueError, KeyError) as error:
                    report = {"worker": worker, "observationError": str(error)}
                reports.append(report)
                if not args.check and state == "ready" and report.get("sourceDifferences") == []:
                    print(json.dumps(report, ensure_ascii=False), flush=True)
                    print(f"Submitting the native {args.suite} suite with the matched source files", flush=True)
                    return subprocess.run([
                        "repo", "fleet", "run", f"--on={worker}", "--platform=darwin-arm64",
                        "--seconds=7200", "test-file", "--", *(path.as_posix() for path in tests),
                    ]).returncode
        except (OSError, RuntimeError, subprocess.TimeoutExpired, ValueError, KeyError) as error:
            reports = [{"worker": args.worker, "observationError": str(error)}]
        if reports != previous:
            for report in reports:
                print(json.dumps(report, ensure_ascii=False), flush=True)
            previous = reports
        if args.check:
            return 0 if all(report.get("admission") == "ready" and report.get("sourceDifferences") == [] for report in reports) else 2
        remaining = deadline - time.monotonic()
        if remaining <= 0:
            print("The native worker did not reach matching admission before the observation deadline", flush=True)
            return 2
        time.sleep(min(30, remaining))


if __name__ == "__main__":
    raise SystemExit(main())
