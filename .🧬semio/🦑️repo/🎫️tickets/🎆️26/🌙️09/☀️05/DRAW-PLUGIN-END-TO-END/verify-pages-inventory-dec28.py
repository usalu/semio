from __future__ import annotations

import argparse
import gzip
import hashlib
import json
from pathlib import Path, PurePosixPath


def inspect(root: Path, draw_core: Path | None = None, *, require_release: bool = False) -> dict:
    manifest_text = (root / "semio-release.json").read_bytes()
    manifest = json.loads(manifest_text)
    assert manifest["schema"] == "semio.release/v1"
    assert manifest["kind"] in {"preview", "release"}
    if require_release:
        if manifest["kind"] != "release":
            raise ValueError(f"Expected a production release, found {manifest['kind']}")
        if draw_core is None:
            raise ValueError("A production release requires the issued Draw core")
        receipt = root / ".semio-site.json"
        if not receipt.is_file() or receipt.is_symlink():
            raise ValueError("A production release requires its managed site receipt")
    version_payload = json.dumps(
        [manifest["kind"], manifest["files"]], ensure_ascii=False, separators=(",", ":")
    ).encode()
    assert hashlib.sha256(version_payload).hexdigest() == manifest["version"]
    assert (root / "semio-offline.js").read_bytes().startswith(
        b"const RELEASE = " + manifest_text + b";\n"
    )
    assert (root / ".nojekyll").is_file()
    paths = {}
    wasm = {}
    for row in manifest["files"]:
        path = row["path"]
        relative = PurePosixPath(path)
        assert not relative.is_absolute() and ".." not in relative.parts
        assert path == relative.as_posix() and path not in paths
        file = root / path
        assert len(str(file).encode("utf-16-le")) // 2 <= 256, path
        assert file.is_file() and not file.is_symlink() and file.resolve().is_relative_to(root)
        assert file.stat().st_size == row["bytes"] and row["bytes"] <= 100 * 1024**2, path
        with file.open("rb") as stream:
            assert hashlib.file_digest(stream, "sha256").hexdigest() == row["sha256"], path
        if row.get("content") is not None or path.endswith(".wasm.gz.bin"):
            digest = hashlib.sha256()
            length = 0
            with gzip.open(file, "rb") as stream:
                assert stream.peek(4)[:4] == b"\x00asm", path
                while chunk := stream.read(1024**2):
                    length += len(chunk)
                    digest.update(chunk)
            decoded = {"bytes": length, "sha256": digest.hexdigest()}
            if content := row.get("content"):
                assert decoded == content, path
            wasm[path] = decoded
        paths[path] = row
    assert paths[manifest["entry"]]["start"]
    assert paths["index.html"]["start"] and paths["404.html"]["start"]
    assert any(path.startswith("semio-boot-") and paths[path]["start"] for path in paths)
    if require_release and "🧾️packed.json" not in paths:
        raise ValueError("A production release requires its packed files manifest")
    if "🧾️packed.json" in paths:
        assert paths["🧾️packed.json"]["start"]
        packed = json.loads((root / "🧾️packed.json").read_bytes())
        assert packed["schema"] == "semio.web.packed-files/v1" and isinstance(packed["files"], list)
    draw = None
    if draw_core is not None:
        matches = [facts for path, facts in wasm.items() if PurePosixPath(path).name == draw_core.name + ".gz.bin"]
        with draw_core.open("rb") as stream:
            draw = {"bytes": draw_core.stat().st_size, "sha256": hashlib.file_digest(stream, "sha256").hexdigest()}
        assert matches == [draw], draw_core
    promotion = root / ".semio-site.json"
    if promotion.is_file():
        receipt = json.loads(promotion.read_bytes())
        assert receipt["version"] == 1
        pinned = {row["path"]: row for row in receipt["files"]}
        assert len(pinned) == len(receipt["files"])
        assert set(pinned) == set(paths) | {".nojekyll", "semio-release.json", "semio-offline.js"}
        for path, row in paths.items():
            assert pinned[path] == {field: row[field] for field in ("path", "bytes", "sha256")}, path
        for path in set(pinned) - set(paths):
            content = (root / path).read_bytes()
            assert pinned[path]["bytes"] == len(content)
            assert pinned[path]["sha256"] == hashlib.sha256(content).hexdigest()
    return {
        "kind": manifest["kind"],
        "version": manifest["version"],
        "files": len(paths),
        "bytes": sum(row["bytes"] for row in paths.values()),
        "prefetchedFiles": sum(bool(row.get("start")) for row in paths.values()),
        "prefetchedBytes": sum(row["bytes"] for row in paths.values() if row.get("start")),
        "largest": sorted(paths.values(), key=lambda row: row["bytes"], reverse=True)[:3],
        "gzipWasmFiles": len(wasm),
        "drawCore": draw,
        "promotionReceiptSha256": hashlib.sha256(promotion.read_bytes()).hexdigest()
        if promotion.is_file() else None,
    }


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("site", type=Path)
    parser.add_argument("--draw-core", type=Path)
    parser.add_argument("--release", action="store_true", help="require production release evidence")
    args = parser.parse_args()
    try:
        report = inspect(args.site.resolve(), args.draw_core, require_release=args.release)
    except ValueError as error:
        parser.error(str(error))
    print(json.dumps(report, indent=2, ensure_ascii=False))
