"""🛰️ Submit focused glTF tests when a matching fleet worker is ready."""
import argparse
import hashlib
import json
import subprocess
import time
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


def mismatches(worker, paths):
    remote = {}
    for start in range(0, len(paths), 12):
        batch = paths[start:start + 12]
        result = repo_json(
            "fleet", "mesh", "call", worker, "read",
            "--input=" + json.dumps({"paths": batch}, ensure_ascii=False), "--language=en", "--json",
        )
        if not result.get("ok"):
            raise RuntimeError("The authenticated worker source read was refused")
        remote.update((row["path"], row["sha256"]) for row in result["result"]["rows"])
    differences = []
    for path in paths:
        with Path(path).open("rb") as source:
            if remote.get(path) != hashlib.file_digest(source, "sha256").hexdigest():
                differences.append(path)
    return differences


def native_suite(root, suite):
    """🔬️ Keep each placed test tied to the source files examined by the watcher."""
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
                 *sorted(transaction.rglob("mode-tests.rs")), *sorted(retained.glob("*-tests.rs"))]
        composite = root / "🧬️schema" / "🧬️mutations" / "🧩️composite"
        paths = [editor / "🦀️.rs", *sorted(editor_unit.glob("*.json")),
                 Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🧬️schema/📸️snapshot/📷️cameras/🦀️.rs'), Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🧬️schema/📸️snapshot/🧵️source-form-and-json/🦀️.rs'), Path('🧰️framework/🔨️modules/🎒️pack/🔤️json/🧪️tests/🔬️unit/🌉️value-bridge-and-macro-laws/📄️wide-object.json'),
                 Path('🧰️framework/🔨️modules/🎒️pack/🔤️json/🌉️dsl-value-bridge/🦀️.rs'), Path('✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/🧾️payload-wire/🦀️.rs'), Path('🧰️framework/🔨️modules/🎒️pack/🔤️json/🧪️tests/🔬️unit/🌉️value-bridge-and-macro-laws/📄️owned-bridge.json'),
                 Path('🧰️framework/🔨️modules/🎒️pack/🔤️json/✍️text-writer/🦀️.rs'), Path('✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/🦀️.rs'),
                 *sorted(retained.glob("*.rs")), *sorted(retained.glob("*.json")), *sorted((io / "📤️export").glob("*.rs")),
                 *sorted(composite.glob("*.rs")), *sorted((composite / "🔀️append").rglob("*.rs")),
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
        tests = [view / "🧪️tests" / "🔬️unit" / "🦀️.rs", panels / "🦀️.rs"]
        paths = [
            surface / "🎚️config" / "🦀️.rs", surface / "🪟️viewport" / "🦀️.rs", view / "🦀️.rs",
            *sorted((view / "🧫️fixtures").glob("*.json")), *sorted((panels / "🧪️tests").glob("*.json")),
            viewer / "📦️packages" / "🦀️rust" / "Cargo.toml",
        ]
    elif suite == "pack":
        pack = io / "💾️binary" / "📸️snapshot" / "📦️pack"
        tests = [pack / "borrowed-json-path.rs", pack / "borrowed-json-index.rs", pack / "borrowed-json-roots.rs",
                 *sorted(pack.glob("*alias-index.rs")), *sorted(pack.glob("borrowed-snapshot-selected*.rs"))]
        paths = sorted(pack.glob("*.rs")) + sorted(pack.glob("*.json"))
    else:
        tests = [scene / "🧪️tests" / "🔬️unit" / "🦀️.rs"]
        paths = [
            io / "🦀️.rs", scene / "🦀️.rs", scene / "✅️validate" / "🦀️.rs", scene / "🧵️body" / "🦀️.rs",
            *(scene / "🧪️tests" / "🧫️fixtures" / name
              for name in ("assembly.json", "meshopt-budget.json", "meshopt-render-key.json", "draco-render-key.json")),
        ]
    return tests, list(dict.fromkeys(path.as_posix() for path in [*paths, *tests, *dependencies]))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("worker")
    parser.add_argument("gltf_root", type=Path)
    parser.add_argument("--suite", choices=["scene", "package", "editor", "pack", "viewer", "all"], default="scene")
    parser.add_argument("--wait", type=int, default=1200)
    parser.add_argument("--check", action="store_true", help="Inspect admission and file bytes without dispatching")
    args = parser.parse_args()
    tests, paths = native_suite(args.gltf_root, args.suite)
    deadline = time.monotonic() + args.wait
    previous = None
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
            return 0 if all("observationError" not in report for report in reports) else 2
        remaining = deadline - time.monotonic()
        if remaining <= 0:
            print("The native worker did not reach matching admission before the observation deadline", flush=True)
            return 2
        time.sleep(min(30, remaining))


if __name__ == "__main__":
    raise SystemExit(main())
