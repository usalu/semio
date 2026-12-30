"""📦️ Stage the accessibility source revision through the canonical static publisher."""

from argparse import ArgumentParser
from hashlib import sha256
from pathlib import Path
from tempfile import mkdtemp
import json
import runpy
import subprocess

TICKET = Path(__file__).resolve().parent
WORKSPACE = next(parent for parent in TICKET.parents if (parent / "🧰️framework").is_dir())
SIBLING = next((WORKSPACE / ".🧬semio").glob("*/🎫️tickets/*/*/*/SHOOTING-PLUGIN-END-TO-END"))
OUTPUT = SIBLING / "🗑️generated"
BASELINE = OUTPUT / "q2/.semio-site.json"
BASELINE_SHA = "59aa7f7be7e5d336b5c1509e097d3b08180ca6b65e2af4e3069d27f7a7729802"
CORE = WORKSPACE / ".cache/b/p/m/browser/release/modules/🎥️shooting/semio_hub_shooting_component.core.wasm"
COMMANDS = next((WORKSPACE / "✏️s/🔌️plugins/🎥️shooting").glob("🗿️artifacts/*/🏅️standards/*/🪆️subsets/*/✏️editor/🎮️commands"))
NATIVE_SOURCES = [COMMANDS / group / "🦀️.rs" for group in ("📦️asset", "🎥️camera", "📷️shot", "🗂️selection")]
ELEMENTS = next((WORKSPACE / "🧰️framework").glob("*/💻️os/🔨️modules/📺️renderer/*/🧱️elements"))
SOURCES = [ELEMENTS / relative for relative in (
    "🌐️LanguageSwitch/🟦️.tsx",
    "🖼️IconRenderHost/🔍️sheet-view/🟦️.tsx",
    "🏛️ShellHost/🗂️local-documents/🟦️.ts",
    "🏛️ShellHost/🗂️local-documents/🟦️.tsx",
    "🏛️ShellHost/🗂️local-documents/🚧️library-mode/🟦️.ts",
    "🏛️ShellHost/📤️document-transfer-tabs/🔸️document-transfer-ref/🟦️.tsx",
    "🏛️ShellHost/📤️document-transfer-tabs/📦️archive-byte-references/🟦️.ts",
)] + [WORKSPACE / "🧰️framework/🔨️modules" / relative for relative in (
    "🌐️browser-bundle/🔍️document-query/🟦️.ts",
    "🌐️browser-bundle/🔍️document-query/current-byte-files.ts",
    "🌐️browser-bundle/🔍️document-query/current-byte-range-effect.ts",
    "🌐️browser-bundle/🔍️document-query/retained-byte-range-plan.ts",
    "📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts",
    "📐️geometry/🔺️triangulation/🟦️.ts",
    "🖱️ui/🧱️elements/🪢️SharedBorderRow/🟦️.tsx",
    "🖱️ui/🌐️i18n/🧩️content-hosts/🟦️.ts",
)]


OS_MODULES = next((WORKSPACE / "🧰️framework").glob("*/💻️os/🔨️modules"))
LIBRARY_SOURCES = [ELEMENTS / relative for relative in (
    "🔌️PluginRuntime/🔗️channel-adapter/🟦️.ts",
    "🔌️PluginRuntime/🧷️handle-contract/🟦️.ts",
    "🔌️PluginRuntime/📥️invocation-frames/🟦️.ts",
    "🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx",
    "🏛️ShellHost/📤️document-transfer-tabs/📤️export-references/🟦️.ts",
    "🏛️ShellHost/🆕️new-document/🟦️.ts",
    "🏛️ShellHost/🚪️program-retirement/🟦️.ts",
    "🏛️ShellHost/🔗️document-rebind/🟦️.ts",
    "🏛️ShellHost/🚑️guest-recovery/🟦️.ts",
    "🏛️ShellHost/🚑️guest-recovery/🪝️hook/🟦️.tsx",
    "🏛️ShellHost/🚑️guest-recovery/📦️archive-proof/🟦️.ts",
    "🏛️ShellHost/🧵️backbone-worker/📬️document-event-messages/🟦️.ts",
    "🏛️ShellHost/🗄️shell-uri-documents/🔸️open-document/🟦️.ts",
    "🏛️ShellHost/🗄️shell-uri-documents/🟠️close-document/🟦️.ts",
    "🏛️ShellHost/🗨️dialog-origin/🛂️admission/📄️document/🟦️.ts",
    "🏛️ShellHost/🔒️identity-document-ports/📎️hub-port-and-document-backbone/🟦️.ts",
    "🛠️ShellHelpers/🧊️static-site/🚧️supersede/🟦️.ts",
    "🛠️ShellHelpers/🧊️model-file/🟦️.ts",
    "🛠️ShellHelpers/🧊️model-file/🔄️conversion/🟦️.ts",
    "📚️DocumentLibrary/🟦️.tsx",
    "📚️DocumentLibrary/🪝️shell/🟦️.tsx",
    "📚️DocumentLibrary/📥️imported/🟦️.ts",
    "📚️DocumentLibrary/🧳️previous/🟦️.ts",
    "📚️DocumentLibrary/🧭️session/🟦️.ts",
    "📚️DocumentLibrary/💾️save-state/🟦️.tsx",
    "📚️DocumentLibrary/📛️name/🟦️.ts",
    "📚️DocumentLibrary/🚪️opening/🟦️.ts",
    "📚️DocumentLibrary/🗄️browser-documents/🎟️writers/🟦️.ts",
    "📚️DocumentLibrary/🧬️schema/🔣️.json",
)] + [OS_MODULES / relative for relative in (
    "🧑‍💻dev/🌐️site/🟦️.ts",
    "🧑‍💻dev/🔖️channel-version/📌️pin/🔣️.json",
    "🔌️plugin/📇️registry/🛂️descriptor-verification/🧬️schema/🔣️.json",
    "🔌️plugin/🌐️browser-bundle/🎯️action-handoff/🧬️schema/🔣️.json",
    "📇️directory/🧬️schema/🔣️.json",
    "🏪️store/🌐️browser-store/🟦️.ts",
    "🏪️store/🌐️browser-store/📚️library/🟦️.ts",
    "🏪️store/🌐️browser-store/🫧️images/🟦️.ts",
    "🏪️store/🌐️browser-store/🤝️handover/🟦️.ts",
    "🏪️store/🌐️browser-store/🧬️schema/🔣️.json",
    "🏪️store/👷️worker/🪪️sharing-key/🟦️.ts",
    "🏪️store/👷️worker/🚪️artifact-open/🟦️.ts",
    "🏪️store/👷️worker/📮️hub-outbox/🔁️restore/🟦️.ts",
)] + [WORKSPACE / "🧰️framework/🔨️modules" / relative for relative in (
    "🌐️browser-bundle/🎯️action-handoff/🟦️.ts",
    "🌐️browser-bundle/🎯️action-handoff/🧾️commit-witness/🔀️exchange/🧬️schema/🔣️.json",
    "📇️directory/🧬️schema/📂️document-open/🟦️.ts",
    "🛰️backbone/🔀️message/🟦️.ts",
    "🛰️backbone/🧱️worker-wire/🟦️.ts",
    "🛰️backbone/📨️worker-messages/📬️archive-event.schema.json",
    "🛰️backbone/📨️worker-messages/📬️archive-receipt.schema.json",
    "🪢️wire-contracts/🟦️.ts",
    "🧾️app-channel/🟦️.ts",
    "🧾️app-channel/🗃️archive-load-host/🟦️.ts",
    "🧾️app-channel/🧳️archive-transfer/🟦️.ts",
    "🧾️app-channel/🔢️request-sequence/🟦️.ts",
    "🧾️app-channel/🎛️command-codec/🟦️.ts",
    "🧾️app-channel/🏷️codec-primitives/🟦️.ts",
    "🧾️app-channel/🎞️frame-codec/🟦️.ts",
    "🧾️app-channel/📜️replay-coverage-wire/🟦️.ts",
    "🧾️app-channel/📜️replay-coverage-wire/📐️policy.json",
    "🧾️app-channel/🧮️replay-coverage/🟦️.ts",
    "🧾️app-channel/🧮️replay-coverage/client.ts",
    "🧾️app-channel/🧮️replay-coverage/🔣️.json",
)] + [WORKSPACE / "🧰️framework/📦️packages/🟦️typescript/🛰️backbone/🟦️.ts"]


def stage_paths(checkpoint, inputs):
    """♻️ Reuses a completed input-specific stage or reserves an isolated new attempt."""
    if checkpoint.is_symlink() or not checkpoint.resolve().is_relative_to((TICKET / "🗑️generated").resolve(strict=True)):
        raise ValueError("The stage checkpoint must be under the ticket generated folder")
    key = sha256(json.dumps(inputs, sort_keys=True).encode()).hexdigest()[:16]
    prefix = f"{checkpoint.stem}-{key}-"
    for completed in sorted(checkpoint.parent.iterdir()):
        if completed.suffix != ".json" or not completed.stem.startswith(prefix) or completed.is_symlink() or not completed.is_file():
            continue
        name = completed.stem[len(prefix):]
        if not name.startswith("s-"):
            continue
        attempt = OUTPUT / name
        if not attempt.is_symlink() and (attempt / "p").is_dir():
            return attempt / "r", attempt / "p", completed
    attempt = Path(mkdtemp(prefix="s-", dir=OUTPUT))
    return attempt / "r", attempt / "p", checkpoint.with_name(f"{prefix}{attempt.name}.json")


def main(argv=None):
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("--current-library", action="store_true")
    parser.add_argument("--after-stage", type=Path)
    parser.add_argument("--stage-checkpoint", type=Path)
    parser.add_argument("--site-snapshot", type=Path)
    parser.add_argument("--site-patch", type=Path)
    native = parser.add_mutually_exclusive_group()
    native.add_argument("--native-core-sha256")
    native.add_argument("--after-native", type=Path)
    args = parser.parse_args(argv)
    if (args.native_core_sha256 or args.after_native) and not args.current_library:
        parser.error("A native core update requires --current-library")
    release = runpy.run_path(str(TICKET / "release-after-native.py"))
    if args.after_stage:
        release["wait_for_run"](args.after_stage)
    core_pin = args.native_core_sha256
    if args.after_native:
        release["wait_for_native"](args.after_native)
        core_pin = release["sha"](CORE)
    sources = SOURCES + LIBRARY_SOURCES if args.current_library else SOURCES
    snapshot = release["read_site_snapshot"](args.site_snapshot, WORKSPACE) if args.site_snapshot else None
    source_root = Path(snapshot["path"]) if snapshot else WORKSPACE
    site_paths = [path.relative_to(WORKSPACE) for path in sources]
    site_pins = [(path.as_posix(), sha256((source_root / path).read_bytes()).hexdigest()) for path in site_paths]
    native_pins = [(path.relative_to(WORKSPACE).as_posix(), sha256(path.read_bytes()).hexdigest()) for path in NATIVE_SOURCES] if core_pin else []
    patch = release["site_patch_binding"](args.site_patch, source_root if snapshot else None, dict(site_pins)) if args.site_patch else None
    checkpoint = args.stage_checkpoint
    if checkpoint:
        inputs = [BASELINE_SHA, core_pin, site_pins, native_pins]
        if snapshot:
            inputs.append(snapshot)
        if patch:
            inputs.append(patch)
        raw, candidate, checkpoint = stage_paths(checkpoint, inputs)
    else:
        raw_name, candidate_name = ("b1", "b2") if args.current_library else ("a1", "a2")
        if core_pin:
            raw_name, candidate_name = "b3", "b4"
        raw, candidate = OUTPUT / raw_name, OUTPUT / candidate_name
    command = [
        "repo", "tools", "exec", "--light", "python", "--", "-B", str(TICKET / "stage-startup-update.py"),
        "--sibling", str(SIBLING), "--baseline", str(BASELINE), "--baseline-sha256", BASELINE_SHA,
        "--destination", str(WORKSPACE.parent / "3d-to-2d.semio-tech.com"),
        "--raw", str(raw), "--candidate", str(candidate), "--core", str(CORE),
    ]
    if snapshot:
        command.extend(("--site-snapshot", str(source_root)))
    if patch:
        command.extend(("--site-patch", patch["path"]))
    for path, digest in site_pins:
        command.extend(("--source", path, digest))
    if core_pin:
        command.extend(("--native-core-sha256", core_pin))
        for path, digest in native_pins:
            command.extend(("--native-source", path, digest))
    if checkpoint:
        command.extend(("--stage-checkpoint", str(checkpoint)))
    subprocess.run(command, cwd=WORKSPACE, check=True)
    print(f"Staged Shooting package at {candidate}", flush=True)
    return candidate, checkpoint


if __name__ == "__main__":
    main()
