#!/usr/bin/env python3
"""🏪️ Runs the test binaries a `--no-run` build log names, each test alone under a time limit: store-run-tests.py <log>.

A binary of the store tests runs all its tests; every other binary runs only the tests matching the load-history laws.
"""
import concurrent.futures, os, pathlib, re, subprocess, sys

ROOT = pathlib.Path("/Users/ueli/Documents/semio")
COPY = ROOT / ".cache/native-mcp/src"
LIMIT = 60
ONLY = re.compile(r"whole_document_load|an_undone_load_restores|checkpoints_from_before_a_load|history_transition|history_load|past_reads_report_progress|canonical_pair_validation|actual_probe_cursor|original_probe_pack_receiving|guest_input_slot_canceled|elapsed_projection_fence")
ALL = re.compile(r"semio_os_store_tests_03-|kept_document-|batch_receipt-|replication_history-|history_record_decode")
MCP = COPY / "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp"
FOLDERS = {name.replace("-", "_"): str(manifest.parent) for manifest in MCP.rglob("Cargo.toml") for name in re.findall(r'^name = "([^"]+)"', manifest.read_text(encoding="utf-8"), re.M)}
ENV = dict(os.environ, RUST_MIN_STACK="67108864", SEMIO_LANGUAGE="en", SEMIO_TEST_ARTIFACT_DIR=str(ROOT / ".cache/native-mcp/test-artifacts"))


def one(binary, name):
    package = pathlib.Path(binary).parts[-4].replace("-", "_")
    folder = FOLDERS.get(package)
    env = dict(ENV, CARGO_MANIFEST_DIR=folder) if folder else ENV
    try:
        done = subprocess.run([binary, name, "--exact", "--test-threads=1"], capture_output=True, timeout=LIMIT, env=env, cwd=folder or COPY)
    except subprocess.TimeoutExpired:
        return name, "TIMEOUT", ""
    output = (done.stdout + done.stderr).decode(errors="replace")
    return name, "ok" if done.returncode == 0 else f"FAILED {done.returncode}", output


def main():
    log = pathlib.Path(sys.argv[1]).read_text(encoding="utf-8", errors="replace")
    binaries = re.findall(r"^ +Executable .*\((/.*)\)$", log, re.M)
    print(f"{len(binaries)} test binaries")
    failed = 0
    for binary in binaries:
        listing = subprocess.run([binary, "--list"], capture_output=True, text=True, env=ENV, cwd=COPY).stdout
        names = [line[:-6] for line in listing.splitlines() if line.endswith(": test")]
        if not ALL.search(binary):
            names = [name for name in names if ONLY.search(name)]
        if not names:
            continue
        with concurrent.futures.ThreadPoolExecutor(2) as pool:
            results = list(pool.map(lambda name: one(binary, name), names))
        print(f"== {pathlib.Path(binary).name}: {sum(state == 'ok' for _, state, _ in results)} of {len(results)} passed")
        for name, state, output in results:
            if state == "ok":
                continue
            failed += 1
            print(f"{state} {name}")
            lines = output.splitlines()
            print("".join(f"    {line[:600]}\n" for line in [line for line in lines if "PROBE" in line][-8:]), end="")
            at = next((index for index, line in enumerate(lines) if "panicked at" in line), None)
            if at is not None:
                print("    " + "\n    ".join(line[:600] for line in lines[at : at + 5]))
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
