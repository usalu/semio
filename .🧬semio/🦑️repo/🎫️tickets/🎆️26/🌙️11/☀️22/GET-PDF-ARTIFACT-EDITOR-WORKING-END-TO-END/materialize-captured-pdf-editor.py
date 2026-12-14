import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys

PACKAGE = "semio-hub-stdio-pdf-1-7-editors-component"

def sha256(path):
    with path.open("rb") as file:
        return hashlib.file_digest(file, "sha256").hexdigest()

def verified_input(capture):
    receipt = capture / "build-proof.json"
    component = capture / "component.wasm"
    proof = json.loads(receipt.read_text(encoding="utf-8"))
    if (proof.get("version"), proof.get("kind"), proof.get("package"), proof.get("target")) != (
        1, "isolated-staged-pdf-editor", PACKAGE, "wasm32-wasip2",
    ):
        raise ValueError("the capture does not prove a staged PDF editor build")
    observed = proof["artifact"]
    if not proof.get("stagedSources") or not re.fullmatch(r"[a-f0-9]{64}", proof.get("stagedManifestSha256", "")):
        raise ValueError("the capture omitted the exact staged source set")
    if observed["size"] != component.stat().st_size or observed["sha256"] != sha256(component):
        raise ValueError("the captured component no longer matches the staged build receipt")
    return receipt, component, observed["sha256"]

def require_extent(path):
    if len(str(path.absolute()).encode("utf-16-le")) // 2 > 256:
        raise ValueError(f"diagnostic output exceeds the workspace path budget: {path}")

def run(ticket, capture, name):
    ticket, capture = ticket.resolve(), capture.resolve()
    generated = ticket / "🗑️generated"
    if not capture.is_relative_to(generated) or not re.fullmatch(r"[a-z0-9][a-z0-9-]{0,20}", name):
        raise ValueError("capture must be ticket-local and its diagnostic name must be a short directory component")
    staged, component, expected = verified_input(capture)
    staged_hash = sha256(staged)
    output = generated / name
    require_extent(output / (PACKAGE.replace("-", "_") + ".core999.wasm"))
    require_extent(output / "materialization.json")
    prepare = ticket / "prepare-editor-diagnostic.ts"
    attest = generated / "source-acceptance" / "make-diagnostic-proof.mjs"
    inputs = {path: sha256(path) for path in (prepare, attest)}
    output.mkdir()
    delivery = output / "delivery.json"
    environment = {**os.environ, "PDF_EDITOR_DIAGNOSTIC_DIR": name}
    subprocess.run(["repo", "tools", "exec", "--light", "bun", "--", str(prepare), str(component)], env=environment, check=True)
    subprocess.run(["repo", "tools", "exec", "--light", "node", "--", str(attest), str(output), str(component), str(delivery)], env=environment, check=True)
    delivered = json.loads(delivery.read_text(encoding="utf-8"))
    if sha256(staged) != staged_hash or sha256(component) != expected or delivered["component"]["sha256"] != expected:
        raise ValueError("the capture changed during diagnostic materialization")
    if any(sha256(path) != digest for path, digest in inputs.items()):
        raise ValueError("a diagnostic input script changed during materialization")
    record = {
        "version": 1, "kind": "isolated-pdf-editor-materialization",
        "buildReceipt": str(staged), "buildReceiptSha256": staged_hash,
        "capturedComponentSha256": expected,
        "strippedComponentSha256": sha256(output / "editor.wasm"),
        "deliveryProof": str(delivery), "deliveryProofSha256": sha256(delivery),
        "inputs": {str(path): digest for path, digest in inputs.items()},
    }
    receipt = output / "materialization.json"
    with receipt.open("x", encoding="utf-8") as file:
        json.dump(record, file, ensure_ascii=False, indent=2)
        file.write("\n")
    print(receipt)
    print(delivery)

if __name__ == "__main__":
    if len(sys.argv) != 4:
        raise SystemExit("usage: materialize-captured-pdf-editor.py <ticket> <capture-directory> <diagnostic-name>")
    run(Path(sys.argv[1]), Path(sys.argv[2]), sys.argv[3])
