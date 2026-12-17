from pathlib import Path
from urllib.request import urlopen
import argparse, hashlib, json, os, subprocess, time

CUT = "45ee4df2e9a7107cc1e9818c319092c86a514c7a2ac80fedc9262abb17c31260"
GUEST_SHA = "013bbd6453acbe82a877589e15c6fbceaa1f7bce1d656f7976ca67c4f10596e0"
RUN = "20261211T024750153Z-17518-2fn5kr"
TICKET = Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END")
PRODUCTS = Path(".cache/b/p/m")
RENDERER = (PRODUCTS / "renderer/513017abe154c7333be5/prototype/wasm").resolve()
GUEST = PRODUCTS / "c" / CUT / "browser/prototype/modules/🖨️raster"
URL = "http://127.0.0.1:6161"
FRAME_WORKER = Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️frame-worker/🤖️generated/🟨️.js")

def sha(path):
    with Path(path).open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()

def require(condition, message):
    if not condition:
        raise RuntimeError(message)

def tool(name, file, *args):
    return ["repo", "tools", "exec", "--light", name, "--", str(TICKET / file), *args]

parser = argparse.ArgumentParser(description="Mixed integration: fresh managed renderer with held Raster guest and fonts")
parser.add_argument("--renderer-receipt", type=Path, required=True, help="fresh managed compiler semio-wasm-provenance/.../wasm.json")
parser.add_argument("--renderer-cut", help="full digest for a managed held renderer publication")
parser.add_argument("--receipt-witness", type=Path, help="ticket observation captured before compiler scratch retired")
builder = parser.add_mutually_exclusive_group()
builder.add_argument("--builder-run", help="managed renderer publication run id")
builder.add_argument("--builder-observation", type=Path, help="observed direct root command and captured console output")
builder.add_argument("--verified-preflight-run", help="successful recorded verification before the compiler lane retired")
parser.add_argument("--startup-timeout", type=int, default=900)
parser.add_argument("--editor-png", action="store_true", help="also run the existing Editor PNG baseline")
parser.add_argument("--verify-only", action="store_true", help="verify the held product provenance without launching Chrome")
parser.add_argument("--fail-fast", action="store_true", help="end acceptance after the first failed Browser check")
parser.add_argument("--viewer-baseline-only", action="store_true", help="run the unedited Viewer switch as a focused diagnostic")
parser.add_argument("--editor-and-close-only", action="store_true", help="resume after the two Viewer checks passed")
args = parser.parse_args()
if args.renderer_cut:
    require(len(args.renderer_cut) == 64 and all(c in "0123456789abcdef" for c in args.renderer_cut), "invalid renderer cut")
    RENDERER = (PRODUCTS / "renderer/513017abe154c7333be5/prototype/cut" / args.renderer_cut / "wasm").resolve()
generated = TICKET / "🗑️generated"
receipt_path = args.renderer_receipt.resolve()
if args.verified_preflight_run:
    preflight_id = args.verified_preflight_run
    require(preflight_id.isascii() and all(char.isalnum() or char == "-" for char in preflight_id), "invalid preflight run ID")
    preflight_dir = Path(".cache/f/runs") / preflight_id
    preflight_run = json.loads((preflight_dir / "run.json").read_text())
    require(preflight_run["id"] == preflight_id and preflight_run["state"] == "finished" and preflight_run["exitCode"] == 0, "preflight run did not succeed")
    require("raster-live-mixed-acceptance-2026-12-11.py" in preflight_run["command"], "wrong preflight command")
    prefix = "MIXED_INTEGRATION_PROVENANCE "
    recorded = [json.loads(line[len(prefix):]) for line in (preflight_dir / "output.log").read_text().splitlines() if line.startswith(prefix)]
    require(len(recorded) == 1, "wrong preflight result count")
    preflight = recorded[0]
    require(preflight["evidence"] in {"direct-process-observation", "repo-run"}, "preflight must verify the compiler receipt directly")
    require(Path(preflight["rendererReceipt"]).resolve() == receipt_path, "wrong preflight compiler receipt")
    require(preflight["guestCut"] == CUT and preflight["guestCoreSha256"] == GUEST_SHA, "wrong preflight guest")
    builder_id = preflight["builder"]
    outputs = preflight["outputs"]
    evidence = "verified-preflight:" + preflight_id
else:
    if args.builder_observation:
        observation = args.builder_observation.resolve()
        require(args.renderer_cut and observation.parent == generated.resolve(), "direct observation requires a held renderer and a ticket observation")
        run = json.loads(observation.read_text())
        require(run.get("kind") == "direct-process-observation", "wrong direct builder observation")
        require(type(run.get("pid")) is int and run["id"] == f'direct-{run["pid"]}', "invalid observed builder PID")
        require(run["command"].endswith("/bun ./📜️script.ts dev playground raster wgpu prototype --source-cut"), "wrong direct builder command")
        log_path = (observation.parent / run["log"]).resolve()
        require(log_path.parent == observation.parent and sha(log_path) == run["logSha256"], "direct builder transcript differs from observation")
        latest_receipt_time = run["observedAtMs"]
    else:
        builder_run = args.builder_run or RUN
        run_dir = Path(".cache/f/runs") / builder_run
        run = json.loads((run_dir / "run.json").read_text())
        require(run.get("id") == builder_run, "wrong managed run")
        succeeded = run.get("state") == "finished" and run.get("exitCode") == 0
        if args.renderer_cut:
            require("dev playground raster wgpu prototype" in run.get("command", ""), "held renderer requires a managed Raster playground run")
            require(run.get("state") == "running" or succeeded, "held renderer builder did not succeed or remain active")
        else:
            require(succeeded, "requested managed renderer run must have succeeded")
            require("@semio-tech/framework-renderer-wgpu:wasm" in run.get("command", ""), "wrong managed builder")
        log_path = run_dir / "output.log"
        latest_receipt_time = run.get("finishedAtMs", int(time.time() * 1000))
    log = log_path.read_text(errors="replace").splitlines()
    published = any(line.startswith("[renderer-wasm] Published ") and line.endswith(f": {RENDERER}") for line in log)
    require(receipt_path.name == "wasm.json" and receipt_path.parent.parent.name == "semio-wasm-provenance", "not a renderer compiler provenance receipt")
    witness = None
    witness_dir = None
    if args.receipt_witness:
        require(args.builder_observation, "compiler witness requires a direct builder observation")
        witness_dir = args.receipt_witness.resolve()
        require(witness_dir.parent == generated.resolve(), "compiler witness must be in the ticket")
        witness = json.loads((witness_dir / "verified.json").read_text())
        require(Path(witness["receipt"]).resolve() == receipt_path, "compiler witness identifies another receipt")
        retained_receipt = witness_dir / "wasm.json"
        require(sha(retained_receipt) == witness["receiptSha256"], "retained compiler receipt differs from observation")
        receipt = json.loads(retained_receipt.read_text())
        require(witness["sourceCut"] == receipt["sourceCut"] and witness["outputs"] == receipt["outputs"], "retained renderer identity differs from observation")
        require(witness["rawSha256"] == receipt["raw"]["sha256"] and witness["compilerSha256"] == receipt["compiler"]["sha256"], "retained input hashes differ from observation")
        if receipt_path.is_file():
            require(sha(receipt_path) == witness["receiptSha256"], "live compiler receipt differs from observation")
        require(receipt["observedAtMs"] <= witness["observedAtMs"] <= latest_receipt_time, "compiler witness time falls outside the observed build")
    else:
        require(receipt_path.is_file(), "compiler receipt expired before its direct observation")
        receipt = json.loads(receipt_path.read_text())
    require(receipt.get("kind") == "wgpu-wasm" and receipt.get("profile") == "prototype", "wrong renderer receipt")
    require(run["startedAtMs"] <= receipt["builtAtMs"] <= receipt["observedAtMs"] <= latest_receipt_time <= int(time.time() * 1000), "renderer receipt is not fresh for this run")
    if args.builder_observation and not published:
        raw = Path(receipt["raw"]["path"]).resolve()
        observed_dir = raw.parent.relative_to(Path.cwd().resolve()).as_posix()
        compiler_lane = receipt_path.parent.parent.parent
        staged = any(line.startswith("[nx-native] staged 1 deliverable(s) in ") and line.endswith(observed_dir) for line in log)
        require(raw.is_relative_to(compiler_lane) and f"CARGO_BUILD_BUILD_DIR={compiler_lane}" in log, "direct builder transcript did not identify this compiler lane")
        require(staged or witness is not None, "direct builder did not record the staged raw Wasm")
        if witness is None or raw.is_file():
            require(sha(raw) == receipt["raw"]["sha256"], "direct builder raw Wasm differs from receipt")
    else:
        require(published, "managed run did not publish the normal renderer")
    if args.renderer_cut:
        source_cut = receipt.get("sourceCut", {})
        require(source_cut.get("digest") == args.renderer_cut, "wrong held renderer source cut")
        if args.builder_observation:
            source_root = source_cut.get("root", "")
            snapshot_line = f"[snapshot] source root {source_root} digest {args.renderer_cut}"
            require(bool(source_root) and (snapshot_line in log or any(
                line.lstrip().startswith("Compiling semio-") and f"({source_root}/" in line for line in log
            )), "direct builder transcript did not identify this held source cut")
    require(Path(receipt["outputDirectory"]).resolve() == RENDERER, "renderer receipt did not publish normal output")
    outputs = {Path(row["path"]).name: row for row in receipt["outputs"]}
    compiler = receipt["compiler"]
    compiler_path = Path(compiler["path"])
    if witness_dir is not None:
        compiler_path = witness_dir / compiler_path.name
    require(sha(compiler_path) == compiler["sha256"], "renderer compiler observation differs from receipt")
    if args.builder_observation:
        build_record = json.loads(compiler_path.read_text())
        require(build_record["schema"] == "semio.cargo.provenance-receipt/v1" and build_record["status"] == 0 and not build_record["cancelled"], "renderer Cargo capture did not succeed")
        require(build_record["manifest"] == receipt["manifest"] and build_record["cwd"] == receipt["sourceCut"]["root"], "renderer Cargo capture identifies a different held source")
        require(Path(build_record["buildDirectory"]).resolve() == receipt_path.parent.parent.parent, "renderer Cargo capture identifies a different build lane")
    builder_id = run["id"]
    evidence = "direct-process-observation" if args.builder_observation else "repo-run"
for name in ("semio-renderer-wgpu-component.js", "semio-renderer-wgpu-component_bg.wasm"):
    row = outputs[name]
    require(Path(row["path"]).resolve() == RENDERER / name and sha(RENDERER / name) == row["sha256"], "renderer published bytes differ from receipt: " + name)
artifact = json.loads((RENDERER / ".semio-artifact.json").read_text())
require(artifact["owner"] == "wgpu-renderer:prototype", "wrong normal renderer owner")
require(sha(GUEST / "semio_hub_raster_component.core.wasm") == GUEST_SHA, "held guest core differs")
sources = json.loads((GUEST / "🧾️sources.json").read_text())
guest_receipt = json.loads((GUEST / "🧾️receipt.json").read_text())
canonical = json.dumps(sources["rows"], ensure_ascii=False, separators=(",", ":")).encode()
require(hashlib.sha256(canonical).hexdigest() == sources["sourceTreeDigest"] == guest_receipt["sourceTreeDigest"], "guest source receipt mismatch")
require(guest_receipt["pluginId"] == "raster" and guest_receipt["profile"] == "prototype", "wrong guest receipt")
print("MIXED_INTEGRATION_PROVENANCE", json.dumps({"builder": builder_id, "evidence": evidence, "rendererReceipt": str(receipt_path), "outputs": outputs, "guestCut": CUT, "guestCoreSha256": GUEST_SHA, "guestSourceTreeDigest": guest_receipt["sourceTreeDigest"]}), flush=True)
if args.verify_only:
    raise SystemExit(0)

generated.mkdir(exist_ok=True)
renderer_log_label = args.renderer_cut[:12] if args.renderer_cut else "live"
server_log = generated / f"raster-live-mixed-server-{renderer_log_label}.log"
env = {**os.environ, "RASTER_TEST_RENDERER_PUBLICATION": args.renderer_cut or "live", "RASTER_TEST_FONTS_CUT": CUT, "RASTER_TEST_GUEST_CUT": CUT}
env.pop("RASTER_TEST_NORMAL_GUEST", None)
results = {}
with server_log.open("w") as output:
    server = subprocess.Popen(tool("bun", "🔬️raster-mixed-wgpu-server.ts"), env=env, stdout=output, stderr=subprocess.STDOUT)
    try:
        deadline = time.monotonic() + args.startup_timeout
        while time.monotonic() < deadline:
            require(server.poll() is None, "mixed server exited before readiness")
            if "MIXED_WGPU_READY" in server_log.read_text(errors="replace"):
                try:
                    with urlopen(URL + "/?plugin=raster&renderer=wgpu&example=demo", timeout=3) as response:
                        if response.status == 200:
                            break
                except OSError:
                    pass
            time.sleep(2)
        else:
            raise RuntimeError("mixed server readiness timed out")
        subprocess.run(tool("python", "raster-wgpu-http-attest-2026-12-10.py", args.renderer_cut or "live", "--guest-digest", CUT, "--guest-sha", GUEST_SHA, "--frame-worker-sha", sha(FRAME_WORKER), "--url", URL), check=True)
        address = URL + "/?plugin=raster&renderer=wgpu&example=demo"
        checks = [
            ("viewer-baseline", "wgpu-raster-viewer-smoke-2026-12-10.ts", {"RASTER_WGPU_VIEWER_SWITCH_TIMEOUT_MS": "90000", "RASTER_WGPU_VIEWER_EDITED": "0"}),
            ("viewer-edited-roundtrip", "wgpu-raster-viewer-smoke-2026-12-10.ts", {"RASTER_WGPU_VIEWER_SWITCH_TIMEOUT_MS": "600000", "RASTER_WGPU_VIEWER_EDITED": "1"}),
        ]
        if args.viewer_baseline_only:
            checks = checks[:1]
        else:
            if args.editor_and_close_only:
                checks = []
            if args.editor_png or args.editor_and_close_only:
                checks.append(("editor-png", "raster-wgpu-transfer-launch-2026-12-10.ts", {"RASTER_WGPU_NAVIGATION_TIMEOUT_MS": "360000"}))
            checks.append(("close", "wgpu-close-transport-probe-2026-12-10.ts", {"RASTER_WGPU_CLOSE_TIMEOUT_MS": "90000"}))
        for name, script, extra in checks:
            print("MIXED_CHECK_START", name, flush=True)
            result = subprocess.run(tool("bun", script, address), env={**env, **extra})
            results[name] = result.returncode
            print("MIXED_CHECK_END", name, result.returncode, flush=True)
            if args.fail_fast and result.returncode:
                break
        print("MIXED_INTEGRATION_RESULTS", json.dumps(results), flush=True)
        if any(results.values()):
            raise SystemExit(1)
    finally:
        server.terminate()
        try:
            server.wait(timeout=20)
        except subprocess.TimeoutExpired:
            print("Mixed server did not stop after SIGTERM; inspect its owned repo run", flush=True)
