"""📦️ Stage a narrow Shooting startup UI update against the verified native browser product."""

import argparse
import json
import os
from pathlib import Path
import re
import runpy
import shutil
from tempfile import NamedTemporaryFile

TICKET = Path(__file__).resolve().parent
release = runpy.run_path(str(TICKET / "release-after-native.py"))
PYTHON = release["PYTHON"]
protect = release["protect"]
roster = release["roster"]
run = release["run"]
sha = release["sha"]
FROZEN = Path.home() / ".rb/shooting"
BROWSER_PRODUCT = Path(".cache/b/p/m")
ENTRY_PAGES = {"index.html", "404.html", "🌐️.html"}
PACKED_RECEIPT = "🧾️packed.json"
SHOOTING_MODULE = "🔌️plugin-modules/🎥️shooting/"
SHOOTING_CORE = f"{SHOOTING_MODULE}semio_hub_shooting_component.core.wasm"
HOST_SEQUENCE = Path("🧰️framework/🔨️modules/🧾️app-channel/🔢️request-sequence/🟦️.ts")


def site_code(path):
    parts = Path(path).parts
    return path in ENTRY_PAGES or (
        len(parts) == 2 and parts[0] == "assets" and Path(path).suffix in {".js", ".css"}
    )


def shooting_core_part(path):
    prefix = f"{SHOOTING_CORE}.gz."
    index = path.removeprefix(prefix)
    return index != path and len(index) == 3 and index.isascii() and index.isdecimal()


def verify_update_paths(changed, replace_core):
    allowed = {path for path in changed if site_code(path)}
    if replace_core:
        parts = {path for path in changed if shooting_core_part(path)}
        if not parts or PACKED_RECEIPT not in changed:
            raise ValueError("The replacement did not change the Shooting core and packed receipt")
        allowed.update(path for path in changed if path.startswith(SHOOTING_MODULE))
        allowed.add(PACKED_RECEIPT)
    unexpected = sorted(changed - allowed)
    if not changed or unexpected:
        raise ValueError(f"Unexpected update paths: {unexpected}, {len(changed)} changed entries")


def verify_packed_update(before, after, core_sha256):
    remaining = [entry for entry in after["files"] if entry["path"] != SHOOTING_CORE]
    prior = [entry for entry in before["files"] if entry["path"] != SHOOTING_CORE]
    cores = [entry for entry in after["files"] if entry["path"] == SHOOTING_CORE]
    if remaining != prior or len(cores) != 1 or cores[0]["sha256"] != core_sha256:
        raise ValueError("Packed manifest differs outside the accepted Shooting core replacement")


def verify_module_files(roster, native_module):
    for path, (size, digest) in roster.items():
        if not path.startswith(SHOOTING_MODULE) or shooting_core_part(path):
            continue
        member = native_module / path.removeprefix(SHOOTING_MODULE)
        if not member.is_file() or member.is_symlink() or member.stat().st_size != size or sha(member) != digest:
            raise ValueError(f"Staged module file differs from the accepted browser component: {path}")


def verify_module_channel(native_module, channel, host):
    browser = re.findall(r"^\s*const HOST_CHANNEL = (\d+);", (native_module / "🌉️bridge.js").read_text(), re.M)
    runtime = re.findall(r"^export const APP_CHANNEL_VERSION = (\d+);", host.read_text(), re.M)
    descriptor = json.loads((native_module / "🔣️.json").read_bytes())
    if browser != [str(channel)] or runtime != [str(channel)] or descriptor["executionProtocol"]["appChannelVersion"] != channel:
        raise ValueError(f"Shooting descriptor, bridge and browser runtime must agree on app channel {channel}")


def bundle_roster(root):
    result = {}
    for path in root.rglob("*"):
        if path.is_symlink():
            raise ValueError(f"Unexpected symlink in the completed bundle: {path}")
        if path.is_file():
            result[path.relative_to(root)] = (path.stat().st_size, sha(path))
    return result


def recover_completed_bundle(sibling, raw, status, sources):
    record = json.loads(status.read_bytes())
    output = status.with_name("output.log").read_text()
    finished = record.get("state") == "finished" and record.get("exitCode") == 0
    recovered = record.get("state") == "failed" and record.get("exitCode") == 143 and "host memory warden cancelled" in output
    if "bundled" not in output.splitlines() or not (finished or recovered):
        raise ValueError("The canonical bundler did not report a completed output")
    generated = sibling / "🗑️generated"
    origin = generated / "site"
    if (generated / "site-bundle.log").stat().st_mtime_ns // 1_000_000 < record["startedAtMs"]:
        raise ValueError("The recovered bundle log is older than its originating run")
    for path, digest in sources.items():
        if sha(FROZEN / path) != digest:
            raise ValueError(f"The completed bundle does not retain its startup source pin: {path}")
    before = bundle_roster(origin)
    if Path("index.html") not in before or Path("🧾️packed.json") not in before:
        raise ValueError("The completed bundle inventory is missing an entry page or packed receipt")
    shutil.copytree(origin, raw)
    if bundle_roster(raw) != before or bundle_roster(origin) != before:
        raise ValueError("The completed canonical bundle changed during the recovery copy")
    print(f"Recovered {len(before)} byte-verified files from the completed canonical bundle", flush=True)


def checkpoint_binding(args, sources):
    return {
        "baselineSha256": args.baseline_sha256,
        "coreSha256": args.native_core_sha256,
        "candidate": str(args.candidate.resolve()),
        "nativeSources": args.native_source,
        "siteSources": {path.as_posix(): digest for path, digest in sources.items()},
    }


def read_stage_checkpoint(path, binding):
    if path.is_symlink() or not path.resolve().is_relative_to((TICKET / "🗑️generated").resolve(strict=True)):
        raise ValueError("The stage checkpoint must be under the ticket generated folder")
    if not path.exists():
        return None
    data = json.loads(path.read_bytes())
    if data["binding"] != binding:
        raise ValueError("The completed stage belongs to different release inputs")
    return data["receiptSha256"]


def write_stage_checkpoint(path, binding, receipt_sha256):
    with NamedTemporaryFile(dir=path.parent, delete=False, mode="w", encoding="utf-8") as file:
        temporary = Path(file.name)
    try:
        temporary.write_text(json.dumps({"binding": binding, "receiptSha256": receipt_sha256}), encoding="utf-8")
        temporary.replace(path)
    finally:
        temporary.unlink(missing_ok=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--sibling", type=Path, required=True)
    parser.add_argument("--baseline", type=Path, required=True)
    parser.add_argument("--baseline-sha256", required=True)
    parser.add_argument("--destination", type=Path, required=True)
    parser.add_argument("--raw", type=Path, required=True)
    parser.add_argument("--candidate", type=Path, required=True)
    parser.add_argument("--core", type=Path, required=True)
    parser.add_argument("--native-core-sha256")
    parser.add_argument("--native-source", nargs=2, action="append", default=[], metavar=("PATH", "SHA256"))
    parser.add_argument("--source", nargs=2, action="append", required=True, metavar=("PATH", "SHA256"))
    parser.add_argument("--recover-completed-bundle", type=Path)
    parser.add_argument("--stage-checkpoint", type=Path)
    parser.add_argument("--site-snapshot", type=Path)
    parser.add_argument("--site-patch", type=Path)
    args = parser.parse_args()
    sources = {Path(path): digest for path, digest in args.source}
    if len(sources) != len(args.source) or any(path.is_absolute() or ".." in path.parts for path in sources):
        raise ValueError("Source pins must be unique workspace-relative files")
    source_snapshot = release["read_site_snapshot"](args.site_snapshot, Path.cwd(), {path.as_posix(): digest for path, digest in sources.items()}) if args.site_snapshot else None
    site_root = Path(source_snapshot["path"]) if source_snapshot else Path.cwd()
    binding = checkpoint_binding(args, sources)
    if source_snapshot:
        binding["siteSnapshot"] = source_snapshot
    site_environment = dict(os.environ, SEMIO_SITE_SOURCE_ROOT=str(site_root))
    site_environment.pop("SEMIO_SITE_SOURCE_PATCH", None)
    site_environment.pop("SEMIO_SITE_SOURCE_PATCHER", None)
    patch = None
    if args.site_patch:
        if args.recover_completed_bundle:
            parser.error("A renderer patch requires building the bundle")
        patch = release["site_patch_binding"](args.site_patch, site_root if source_snapshot else None, {path.as_posix() for path in sources})
        binding["sitePatch"] = patch
        site_environment.update(SEMIO_SITE_SOURCE_PATCH=patch["path"], SEMIO_SITE_SOURCE_PATCHER=str(release["SITE_PATCH_TOOL"]))
    if args.native_core_sha256:
        site_environment.update(SEMIO_SITE_NATIVE_MODULE=str(args.core.parent.resolve()), SEMIO_SITE_NATIVE_CORE_SHA256=args.native_core_sha256)
    previous_receipt = read_stage_checkpoint(args.stage_checkpoint, binding) if args.stage_checkpoint else None
    if args.raw.resolve() == args.candidate.resolve() or any(path.is_symlink() for path in (args.raw, args.candidate)):
        raise ValueError("Raw and normalized staging paths must be different physical paths")
    if previous_receipt is None and any(path.exists() for path in (args.raw, args.candidate)):
        raise FileExistsError("Raw and normalized staging paths must be different and empty")
    if sha(args.baseline) != args.baseline_sha256:
        raise ValueError("Baseline receipt changed")
    if args.native_core_sha256 and sha(args.core) != args.native_core_sha256:
        raise ValueError("Browser component differs from the accepted native release")
    if bool(args.native_source) != bool(args.native_core_sha256):
        raise ValueError("A native core replacement requires its native source pins")
    for path, expected in sources.items():
        if sha(site_root / path) != expected:
            raise ValueError(f"Startup source changed: {path}")
    run(["repo", "tools", "exec", "--light", "bun", "--", TICKET / "stage-source-imports.ts", FROZEN, *sources], env=site_environment)
    before = roster(args.baseline)
    destination = args.destination.resolve(strict=True)
    run([*PYTHON, TICKET / "pages-check.py", destination, "--receipt", args.baseline])
    protect(destination)
    browser_check = [*PYTHON, TICKET / "check-browser-release.py", BROWSER_PRODUCT, "--copy-icon", "clipboard", "--source-root", FROZEN]
    if args.native_core_sha256:
        browser_check.extend(("--live-product-source-root", Path.cwd()))
    for path, digest in args.native_source:
        browser_check.extend(("--source-pin", path, digest))
    run(browser_check)
    if args.native_core_sha256:
        channel_pin = next((path for path in sources if path.as_posix().endswith("🔖️channel-version/📌️pin/🔣️.json")), None)
        if channel_pin is None or HOST_SEQUENCE not in sources:
            raise ValueError("The replacement requires both the app-channel authority and browser runtime source pins")
        channel = json.loads((site_root / channel_pin).read_bytes())["channelVersion"]
        verify_module_channel(args.core.parent, channel, site_root / HOST_SEQUENCE)
    if previous_receipt is None:
        if args.recover_completed_bundle:
            recover_completed_bundle(args.sibling, args.raw, args.recover_completed_bundle, sources)
        else:
            run(
                ["sh", args.sibling / "site-refresh.sh", *sources],
                env=dict(site_environment, SITE_TEST=str(args.raw.absolute())),
            )
    if patch and release["site_patch_binding"](args.site_patch, site_root, {path.as_posix() for path in sources}) != patch:
        raise ValueError("The renderer patch changed while staging")
    for path, expected in sources.items():
        patched = patch.get("targets", {patch.get("target"): patch.get("sourceSha256")}) if patch else {}
        frozen_expected = patched.get(path.as_posix(), expected)
        if sha(site_root / path) != expected or sha(FROZEN / path) != frozen_expected:
            raise ValueError(f"Startup source changed while staging: {path}")
    if patch:
        run(["repo", "tools", "exec", "--light", "bun", "--", TICKET / "stage-source-imports.ts", FROZEN, *sources], env=dict(site_environment, SEMIO_SITE_SOURCE_ROOT=str(FROZEN)))
    if previous_receipt is None:
        run([*PYTHON, args.sibling / "site-publish.py", args.raw, args.candidate])
    receipt = args.candidate / ".semio-site.json"
    receipt_sha256 = sha(receipt)
    if previous_receipt is not None and receipt_sha256 != previous_receipt:
        raise ValueError("The verified stage receipt changed before reusing it")
    after = roster(receipt)
    changed = {path for path in before.keys() | after.keys() if before.get(path) != after.get(path)}
    verify_update_paths(changed, bool(args.native_core_sha256))
    if args.native_core_sha256:
        verify_packed_update(
            json.loads((destination / PACKED_RECEIPT).read_bytes()),
            json.loads((args.candidate / PACKED_RECEIPT).read_bytes()),
            args.native_core_sha256,
        )
        verify_module_files(after, args.core.parent)
        verify_module_channel(args.candidate / SHOOTING_MODULE, channel, FROZEN / HOST_SEQUENCE)
    if roster(destination / ".semio-site.json") != before:
        raise ValueError("Installed site ownership changed during staging")
    run([*PYTHON, TICKET / "pages-check.py", args.candidate, "--component-core", args.core])
    if args.native_core_sha256 and sha(args.core) != args.native_core_sha256:
        raise ValueError("Accepted browser component changed during staging")
    if args.native_core_sha256:
        run(browser_check)
    if sha(receipt) != receipt_sha256:
        raise ValueError("The stage receipt changed during verification")
    if args.stage_checkpoint and previous_receipt is None:
        write_stage_checkpoint(args.stage_checkpoint, binding, receipt_sha256)
    print(f"Verified staged startup update: {receipt_sha256}", flush=True)
    for path in sorted(changed):
        print(path)


if __name__ == "__main__":
    main()
