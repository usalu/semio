"""🌐️ Run the exact staged Draw release in two browser engines."""
from __future__ import annotations

import argparse
from contextlib import contextmanager
from hashlib import sha256
from importlib.util import module_from_spec, spec_from_file_location
import json
import os
from pathlib import Path
import re
import subprocess
from threading import Thread
import time

TICKET = Path(__file__).resolve().parent
STAGE = os.environ.get("SEMIO_DRAW_STAGE_RUN", "20270101T105400628Z-14209-0d3qnd")
CANDIDATE = TICKET / "🗑️generated" / "r0548"
BASELINE = Path.home() / "Documents" / "draw.semio-tech.com"
BASELINE_PIN = (
    "7ab3157cb4d5c4a35cec3f868c097baeac0799fe54b4ff452a0ce70caad09c20",
    "1365884227722bb18a5231975555ee53447bded18a2641b3050d2638d3134e8e",
)


def ticket_script(name: str):
    spec = spec_from_file_location(name, TICKET / (name + ".py"))
    module = module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def candidate_pin(candidate: Path) -> tuple[str, str]:
    raw = (candidate / "semio-release.json").read_bytes()
    manifest = json.loads(raw)
    version = manifest.get("version")
    if manifest.get("kind") != "release" or not isinstance(version, str) or not re.fullmatch(r"[a-f0-9]{64}", version):
        raise ValueError("A valid production release manifest is required")
    return version, sha256(raw).hexdigest()


def preview_pin(baseline: Path, expected: tuple[str, str]) -> tuple[str, str]:
    raw = (baseline / "semio-release.json").read_bytes()
    if sha256(raw).hexdigest() != expected[1]:
        raise ValueError("The installed Draw preview baseline changed")
    manifest = json.loads(raw)
    if manifest.get("kind") != "preview" or manifest.get("version") != expected[0]:
        raise ValueError("The installed Draw preview baseline changed")
    return expected


def smoke_commands(origin: str, output: Path, pin: tuple[str, str]) -> list[list[str]]:
    args = ["repo", "capacity", "run", "--memory=1280", "--", "repo", "tools", "exec", "--light", "node", "--",
            str(TICKET / "pages-smoke-dec28.mjs"), origin]
    release = ["--release-version", pin[0], "--manifest-sha256", pin[1]]
    return [
        [*args, "en", "chromium", str(output / "chromium.png"), "--offline", "--evict-offline-check", *release],
        [*args, "de", "webkit", str(output / "webkit.png"), *release],
    ]


def raster_journey_command(script: str, origin: str, candidate: Path, output: Path, pin: tuple[str, str]) -> list[str]:
    path = candidate / "🔌️plugin-modules" / "🖍️draw" / "🧾️receipt.json"
    wasm = json.loads(path.read_bytes()).get("wasmSha256")
    if not isinstance(wasm, str) or not re.fullmatch(r"[a-f0-9]{64}", wasm):
        raise ValueError("The Draw component receipt does not identify its Wasm")
    return [
        "repo", "capacity", "run", "--memory=1280", "--", "repo", "tools", "exec", "--light", "node", "--",
        str(TICKET / script), origin, "en", str(output), wasm, *pin,
    ]


def detail_command(origin: str, candidate: Path, output: Path, pin: tuple[str, str], *, display_scale_only: bool = False) -> list[str]:
    command = raster_journey_command("draw-zoom-detail-journey-dec30.mjs", origin, candidate, output, pin)
    if display_scale_only:
        command.append("--display-scale-only")
    return command


def visible_pane_command(origin: str, candidate: Path, output: Path, pin: tuple[str, str]) -> list[str]:
    return raster_journey_command("draw-visible-pane-raster-journey-dec30.mjs", origin, candidate, output, pin)


def raster_handoff_command(origin: str, candidate: Path, output: Path, pin: tuple[str, str]) -> list[str]:
    return raster_journey_command("draw-raster-handoff-journey-dec30.mjs", origin, candidate, output, pin)


def journey_command(origin: str, output: Path, pin: tuple[str, str], journey: str, *, locale: str = "en", engine: str = "chromium") -> list[str]:
    return [
        "repo", "capacity", "run", "--memory=1280", "--", "repo", "tools", "exec", "--light", "node", "--",
        "✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🧭️journeys.mjs", "--serve", origin, "--locale", locale, "--output", str(output),
        "--journey", journey, "--release-version", pin[0], "--manifest-sha256", pin[1], "--blank-start",
        *(["--browser", engine] if engine != "chromium" else []),
    ]


def upgrade_command(origin: str, screenshot: Path, baseline: tuple[str, str], candidate: tuple[str, str]) -> list[str]:
    return [
        "repo", "capacity", "run", "--memory=1280", "--", "repo", "tools", "exec", "--light", "node", "--",
        str(TICKET / "pages-smoke-dec28.mjs"), origin, "en", "chromium", str(screenshot),
        "--online", candidate[0], "--dirty-upgrade", "--preview-upgrade-baseline", "--release-version",
        baseline[0], "--manifest-sha256", baseline[1], "--upgrade-manifest-sha256", candidate[1],
    ]


@contextmanager
def serve_pages(baseline: Path, candidate: Path):
    host = ticket_script("serve-pages-upgrade-dec28")
    with host.pages_upgrade_server(baseline, candidate, 0) as server:
        listener = Thread(target=server.serve_forever, daemon=True)
        listener.start()
        try:
            yield f"http://127.0.0.1:{server.server_port}/"
        finally:
            server.shutdown()
            listener.join()


def verified_candidate(candidate: Path, workspace: Path, *, installed: bool = False) -> None:
    producer = ticket_script("watch-draw-release-candidate-dec30")
    subprocess.run(
        ["repo", "tools", "exec", "--light", "python", "--", "-B", str(TICKET / "verify-pages-inventory-dec28.py"),
         str(candidate), "--release", "--workspace", str(workspace), "--draw-core", str(workspace / producer.DRAW_CORE),
         "--vite-dist", str(workspace / producer.VITE_OUTPUT), *(["--installed"] if installed else [])], cwd=workspace, check=True,
    )


def browser_env(workspace: Path) -> dict[str, str]:
    tools = workspace / ".🧬semio" / "🦑️repo" / "⚡️cache" / "tools" / "ms-playwright"
    return {**os.environ, "PLAYWRIGHT_BROWSERS_PATH": str(tools)}


def forced_recovery_command(origin: str, pin: tuple[str, str]) -> list[str]:
    return ["repo", "tools", "exec", "--light", "node", "--",
            str(TICKET / "draw-force-copy-pages-dec30.mjs"), origin, "release", *pin]


def accept(workspace: Path) -> None:
    verified_candidate(CANDIDATE, workspace)
    pin = candidate_pin(CANDIDATE)
    output = CANDIDATE.parent / "r0548-smoke"
    output.mkdir(exist_ok=True)
    env = browser_env(workspace)
    with serve_pages(CANDIDATE, CANDIDATE) as origin:
        for command in [
            *smoke_commands(origin, output, pin),
            detail_command(origin, CANDIDATE, output / "zoom", pin),
            detail_command(origin, CANDIDATE, output / "display-scale", pin, display_scale_only=True),
            visible_pane_command(origin, CANDIDATE, output / "visible-pane", pin),
            raster_handoff_command(origin, CANDIDATE, output / "raster-handoff", pin),
            journey_command(origin, output / "handover", pin, "tabHandover"),
            journey_command(origin, output / "canvas-retirement", pin, "canvasRetirement"),
            journey_command(origin, output / "touch", pin, "mobileTouch"),
            journey_command(origin, output / "brush-pressure", pin, "brushPressure"),
            *(journey_command(origin, output / ("gradient-" + locale), pin, "gradientHandles", locale=locale)
              for locale in ("en", "de")),
            *(journey_command(origin, output / ("keyboard-" + locale), pin, "keyboardShapeModifiers", locale=locale)
              for locale in ("en", "de")),
            *(journey_command(origin, output / ("clipboard-" + locale), pin, "clipboardSource", locale=locale)
              for locale in ("en", "de")),
            *(journey_command(origin, output / ("pattern-" + locale), pin, "patternPreview", locale=locale)
              for locale in ("en", "de")),
            forced_recovery_command(origin, pin),
        ]:
            subprocess.run(command, cwd=workspace, env=env, check=True)
    baseline_pin = preview_pin(BASELINE, BASELINE_PIN)
    subprocess.run(
        ["repo", "tools", "exec", "--light", "python", "--", "-B", str(TICKET / "verify-installed-preview-baseline-dec30.py"),
         str(BASELINE)], cwd=workspace, check=True,
    )
    with serve_pages(BASELINE, CANDIDATE) as origin:
        subprocess.run(upgrade_command(origin, output / "upgrade.png", baseline_pin, pin), cwd=workspace, env=env, check=True)
    verified_candidate(CANDIDATE, workspace)
    if candidate_pin(CANDIDATE) != pin:
        raise ValueError("The Draw candidate changed during browser acceptance")
    preview_pin(BASELINE, baseline_pin)
    print(f"Draw Pages browser acceptance passed for {pin[0]} ({pin[1]})", flush=True)


def probe_forced_recovery(workspace: Path) -> None:
    verified_candidate(CANDIDATE, workspace)
    pin = candidate_pin(CANDIDATE)
    with serve_pages(CANDIDATE, CANDIDATE) as origin:
        subprocess.run(forced_recovery_command(origin, pin), cwd=workspace, check=True)


def probe_pattern_preview(workspace: Path) -> None:
    verified_candidate(CANDIDATE, workspace)
    pin = candidate_pin(CANDIDATE)
    output = CANDIDATE.parent / "r0548-pattern"
    env = browser_env(workspace)
    with serve_pages(CANDIDATE, CANDIDATE) as origin:
        for locale in ("en", "de"):
            subprocess.run(journey_command(origin, output / locale, pin, "patternPreview", locale=locale),
                           cwd=workspace, env=env, check=True)


def probe_crop(workspace: Path) -> None:
    verified_candidate(CANDIDATE, workspace)
    pin = candidate_pin(CANDIDATE)
    output = CANDIDATE.parent / "r0548-crop"
    env = browser_env(workspace)
    failed = []
    with serve_pages(CANDIDATE, CANDIDATE) as origin:
        for path, locale, engine in (("cropRaster", "en", "chromium"), ("cropRasterPicker", "de", "webkit")):
            command = journey_command(origin, output / locale, pin, path, locale=locale, engine=engine)
            if subprocess.run(command, cwd=workspace, env=env, check=False).returncode:
                failed.append(f"{path} ({locale}, {engine})")
    verified_candidate(CANDIDATE, workspace)
    if candidate_pin(CANDIDATE) != pin:
        raise ValueError("The Draw candidate changed during browser crop verification")
    if failed:
        raise ValueError("Draw browser crop verification failed for " + ", ".join(failed))
    print(f"Draw browser crop verification passed for {pin[0]} ({pin[1]})", flush=True)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--watch-stage", action="store_true")
    probes = parser.add_mutually_exclusive_group()
    probes.add_argument("--forced-recovery", dest="probe", action="store_const", const=probe_forced_recovery,
                        help="Run the forced-recovery journey on the verified candidate")
    probes.add_argument("--pattern-preview", dest="probe", action="store_const", const=probe_pattern_preview,
                        help="Check pattern preview and application on the verified candidate")
    probes.add_argument("--crop", dest="probe", action="store_const", const=probe_crop,
                        help="Check crop through native drop and picker on the verified candidate")
    args = parser.parse_args()
    workspace = Path.cwd()
    if not TICKET.is_relative_to(workspace):
        parser.error("Run from the shared semio workspace")
    producer = ticket_script("watch-draw-release-candidate-dec30")
    if args.watch_stage:
        print(f"Waiting for the verified Draw candidate from {STAGE}", flush=True)
    while True:
        try:
            receipt = producer.producer_record(STAGE)
        except (subprocess.TimeoutExpired, subprocess.CalledProcessError):
            if not args.watch_stage:
                raise
            print(f"Waiting to observe Draw run {STAGE} after a receipt read failed", flush=True)
            time.sleep(30)
            continue
        if receipt.get("id") != STAGE or "watch-draw-release-candidate-dec30.py" not in receipt.get("command", ""):
            raise ValueError("Unexpected Draw stage receipt")
        if receipt.get("state") == "finished" and receipt.get("exitCode") == 0:
            (args.probe or accept)(workspace)
            return
        if receipt.get("state") != "running" or not args.watch_stage:
            raise ValueError("Canonical Draw stage has not succeeded")
        time.sleep(30)


if __name__ == "__main__":
    try:
        main()
    except (ValueError, subprocess.SubprocessError) as error:
        raise SystemExit(str(error))
