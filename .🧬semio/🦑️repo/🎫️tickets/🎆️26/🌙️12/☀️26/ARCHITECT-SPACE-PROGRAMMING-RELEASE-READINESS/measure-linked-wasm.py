#!/usr/bin/env python3
"""Measure actual linked Wasm from Cargo's artifact stream without extracting cores."""
import argparse
import hashlib
import json
import os
from pathlib import Path

CHUNK = 1024 * 1024

def digest_span(stream, start, end):
    stream.seek(start)
    digest = hashlib.sha256()
    remaining = end - start
    while remaining:
        data = stream.read(min(CHUNK, remaining))
        if not data:
            raise ValueError("truncated file during hashing")
        digest.update(data)
        remaining -= len(data)
    return digest.hexdigest()

def byte(stream, at, limit):
    if at >= limit:
        raise ValueError("truncated WebAssembly byte")
    stream.seek(at)
    data = stream.read(1)
    if len(data) != 1:
        raise ValueError("truncated WebAssembly file")
    return data[0]

def unsigned(stream, at, limit):
    value = 0
    scale = 1
    while True:
        item = byte(stream, at, limit)
        at += 1
        value += (item & 127) * scale
        if item < 128:
            return value, at
        scale *= 128
        if scale > 1 << 63:
            raise ValueError("oversized WebAssembly integer")

def sections(stream, start, end):
    at = start + 8
    while at < end:
        ident = byte(stream, at, end)
        size, begin = unsigned(stream, at + 1, end)
        finish = begin + size
        if finish > end:
            raise ValueError("truncated WebAssembly section")
        yield ident, begin, finish
        at = finish

def cores(stream, start, end):
    if end - start < 8:
        raise ValueError("truncated WebAssembly header")
    stream.seek(start)
    header = stream.read(8)
    if header[:4] != bytes([0, 97, 115, 109]):
        raise ValueError("WebAssembly binary required")
    if header[6] == 0:
        count = 0
        for ident, begin, finish in sections(stream, start, end):
            if ident == 3:
                count, _ = unsigned(stream, begin, finish)
                break
        return [{"offset": start, "bytes": end - start, "functions": count, "sha256": digest_span(stream, start, end)}]
    result = []
    for ident, begin, finish in sections(stream, start, end):
        if ident in (1, 4):
            result.extend(cores(stream, begin, finish))
    return result

def identity(info):
    return (info.st_dev, info.st_ino, info.st_size, info.st_mtime_ns, info.st_ctime_ns)

def inspect(path):
    with path.open("rb") as stream:
        before = os.fstat(stream.fileno())
        size = before.st_size
        component = digest_span(stream, 0, size)
        entries = cores(stream, 0, size)
        if identity(before) != identity(os.fstat(stream.fileno())) or identity(before) != identity(path.stat()):
            raise ValueError("artifact changed while measuring")
    return size, component, entries

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--wasm", type=Path, required=True)
    parser.add_argument("--cargo-log", type=Path, required=True)
    parser.add_argument("--source-root", type=Path, required=True)
    parser.add_argument("--source-digest", required=True)
    parser.add_argument("--package", default="semio-hub-architect-component")
    parser.add_argument("--receipt", type=Path)
    parser.add_argument("--config-view", type=Path)
    parser.add_argument("--plugin-id", default="architect")
    args = parser.parse_args()
    root = args.source_root.resolve(strict=True)
    snapshot = json.loads((root / ".snapshot.json").read_bytes())
    if snapshot.get("digest") != args.source_digest:
        raise ValueError("retained source digest changed")
    source_line = f"[snapshot] source root {root} digest {args.source_digest}"
    source_seen = False
    hits = []
    with args.cargo_log.open(encoding="utf-8", errors="replace") as log:
        for line in log:
            if line.strip() == source_line:
                source_seen = True
            if "compiler-artifact" not in line or args.package not in line:
                continue
            try:
                row = json.loads(line)
            except json.JSONDecodeError:
                continue
            package_id = row.get("package_id", "")
            manifest = row.get("manifest_path")
            if row.get("reason") != "compiler-artifact" or not package_id.rsplit("#", 1)[-1].startswith(args.package + "@") or not manifest:
                continue
            try:
                Path(manifest).resolve(strict=True).relative_to(root)
            except (ValueError, FileNotFoundError):
                continue
            for name in row.get("filenames", []):
                if name.endswith(".wasm"):
                    hits.append((row, Path(name)))
    if not source_seen:
        raise ValueError("Cargo run does not name the exact retained source digest")
    if len(hits) != 1:
        raise ValueError(f"expected one exact-source Cargo Wasm artifact; found {len(hits)}")
    row, cargo_path = hits[0]
    cargo_path = cargo_path.resolve(strict=True)
    path = args.wasm.resolve(strict=True)
    size, sha, modules = inspect(path)
    if cargo_path != path:
        cargo_size, cargo_sha, _ = inspect(cargo_path)
        if (cargo_size, cargo_sha) != (size, sha):
            raise ValueError("component differs from managed Cargo artifact")
    receipt_status = "not supplied; component receipt binding unverified"
    receipt_sha = None
    if args.receipt:
        raw = args.receipt.read_bytes()
        if len(raw) > 4096:
            raise ValueError("component receipt exceeds its protocol bound")
        receipt = json.loads(raw)
        if receipt.get("schema") != "semio.plugin.component-receipt/v1" or receipt.get("pluginId") != args.plugin_id or receipt.get("profile") != "release" or receipt.get("target") != "wasm32-wasip2" or receipt.get("wasmBytes") != size or receipt.get("wasmSha256") != sha:
            raise ValueError("component receipt does not bind these exact release bytes")
        receipt_sha = hashlib.sha256(raw).hexdigest()
        receipt_status = "matches exact component bytes; provenance still requires held receipt verification"
    config_status = "not supplied; effective configuration unverified"
    config_sha = None
    if args.config_view:
        config_path = args.config_view.resolve(strict=True)
        raw = config_path.read_bytes()
        if len(raw) > 4456448:
            raise ValueError("Cargo configuration view exceeds its protocol bound")
        config_sha = hashlib.sha256(raw).hexdigest()
        if config_path.name != "view.json" or config_path.parent.name != config_sha:
            raise ValueError("Cargo configuration view digest mismatch")
        config = json.loads(raw)
        profile = config.get("profile") or {}
        plan = profile.get("plan") or {}
        request = plan.get("request") or {}
        expected = {"mode": "release", "target": "wasm32-wasip2", "producer": "artifact", "operation": "build"}
        if Path(config.get("cwd", "")).resolve() != root or any(request.get(k) != v for k, v in expected.items()) or not isinstance(request.get("compositions"), list) or args.package not in request["compositions"]:
            raise ValueError("Cargo configuration view does not name this source and exact component")
        lto = config.get("configuration", {}).get("profile", {}).get("release", {}).get("lto")
        if lto != "thin" or plan.get("target", {}).get("lto") != "thin" or 'profile.release.lto="thin"' not in profile.get("selectors", []):
            raise ValueError("Cargo effective profile and issued selectors do not both require ThinLTO")
        config_status = "matching source and package selection have verified effective Cargo ThinLTO; artifact-to-view issuance still requires live owner evidence"
    print(json.dumps({"sourceRoot": str(root), "sourceDigest": args.source_digest, "packageId": row["package_id"], "manifest": row["manifest_path"], "cargoArtifact": str(cargo_path), "component": str(path), "componentBytes": size, "componentSha256": sha, "cores": modules, "componentReceipt": receipt_status, "componentReceiptSha256": receipt_sha, "configViewSha256": config_sha, "effectiveLto": config_status}, indent=2))

if __name__ == "__main__":
    main()
