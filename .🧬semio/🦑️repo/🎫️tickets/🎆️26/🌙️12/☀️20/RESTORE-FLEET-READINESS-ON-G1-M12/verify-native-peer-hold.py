"""🔬 Recreate both peer review inputs from pinned bytes and parse without code generation."""

from pathlib import Path
import hashlib
import json
import runpy
import subprocess

HERE = Path(__file__).parent
GENERATED = HERE / "🗑️generated"
INPUTS = ("native-publish-hold-peer", "native-daemon-hold-peer")


def main():
    """🧪 Use the installed Rust parser on the exact reconstructed review bytes."""
    for name in INPUTS:
        draft = runpy.run_path(str(HERE / f"{name}.py"))
        base = draft["BASE"]
        record = json.loads((GENERATED / f"{name}-base.json").read_bytes())
        patch = (GENERATED / f"{name}.patch").read_bytes()
        with (draft["BLOBS"] / base[:2] / base).open("rb") as stream:
            raw = stream.read(180001)
        if len(raw) > 180000 or hashlib.sha256(raw).hexdigest() != base or base != record["baseSha256"]:
            raise ValueError(f"{name}: base differs from reviewed bytes")
        if hashlib.sha256(patch).hexdigest() != record["patchSha256"]:
            raise ValueError(f"{name}: patch digest changed")
        lines = patch.decode().splitlines(keepends=True)
        helper = runpy.run_path(str(HERE / "native-hold-stage.py"))
        revised = helper["apply"](raw.decode(), lines[2:]).encode()
        digest = hashlib.sha256(revised).hexdigest()
        if digest != record["revisedSha256"]:
            raise ValueError(f"{name}: rebuilt source differs")
        result = subprocess.run(
            ["repo", "tools", "exec", "--light", "rustc", "--", "-Z", "parse-crate-root-only",
             "--edition=2024", "-"],
            input=revised, stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=16,
        )
        if result.returncode:
            raise OSError(result.stderr.decode(errors="replace")[-2100:])
        print(json.dumps({"input": name, "parsedSha256": digest}), flush=True)


if __name__ == "__main__":
    main()
