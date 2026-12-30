"""🔬 Recreate the wired TypeScript convergence candidate in a disposable ticket directory."""

import hashlib
import json
from pathlib import Path
import re
import runpy
import subprocess
import tempfile

HERE = Path(__file__).parent
G = HERE / "🗑️generated"
HELPER = runpy.run_path(str(HERE / "native-hold-stage.py"))
REPLICA = HELPER["REPLICA"]
MODULE = (REPLICA / "🧩️converge" / "🟦️.ts").as_posix()
SCHEMA = (REPLICA / "🧩️converge" / "🧬️schema" / "🔣️.json").as_posix()


def reconstruct():
    """📐 Recreate exact candidate module and schema, verifying their pinned bases."""
    bases = json.loads((G / "converge-wired-base.json").read_bytes())
    patch = (G / "converge-wired.patch").read_bytes()
    result = {}
    for part in re.split(r"(?m)(?=^--- (?:a/|/dev/null$))", patch.decode()):
        if not part:
            continue
        before, after, *hunks = part.splitlines(keepends=True)
        for name in (MODULE, SCHEMA):
            if before != f"--- a/{name}\n":
                continue
            if after != f"+++ b/{name}\n":
                raise ValueError(f"{name}: mismatched patch target")
            source = Path(name).read_bytes()
            if hashlib.sha256(source).hexdigest() != bases[name]:
                raise ValueError(f"{name}: reviewed base moved")
            result[name] = HELPER["apply"](source.decode(), hunks)
    if set(result) != {MODULE, SCHEMA}:
        raise ValueError("could not reconstruct the complete TypeScript pair")
    return result, hashlib.sha256(patch).hexdigest()


def main():
    """🧪 Run real createConvergeV1 using scratch ports and no real exclude operations."""
    revised, digest = reconstruct()
    src = Path(MODULE).resolve(strict=True)
    with tempfile.TemporaryDirectory(prefix="conv-", dir=G) as temp:
        scratch = Path(temp)
        def resolve(match):
            prefix, part, suffix = match.groups()
            path = "./schema.json" if part.startswith("./🧬️schema/") else str((src.parent / part).resolve())
            return prefix + path + suffix
        text = re.sub(r'(from")((?:\./|\.\./)[^"]+)(")', resolve, revised[MODULE])
        (scratch / "schema.json").write_text(revised[SCHEMA])
        (scratch / "candidate.ts").write_text(text)
        (scratch / "probe.ts").write_text((HERE / "converge-wired-runtime-probe.ts.txt").read_text())
        result = subprocess.run(["repo", "tools", "exec", "--light", "bun", "--", str(scratch / "probe.ts")],
                                capture_output=True, text=True, timeout=24)
        if result.returncode:
            raise OSError(result.stderr[-2000:] or result.stdout[-2000:])
        print(json.dumps({"patchSha256": digest, "result": json.loads(result.stdout)}), flush=True)


if __name__ == "__main__":
    main()
