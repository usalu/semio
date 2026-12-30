"""🔬 Reconstruct the peer review patch and parse the three exact edited modules."""

import hashlib
import json
from pathlib import Path
import re
import runpy
import subprocess

HERE = Path(__file__).parent
PATCH = HERE / "🗑️generated/hold-v4-peer.patch"
SHA256 = "ac1e882edc0921e2fcfe9303937bcd3a368aa205c7a99289fc1f2c0c5170fbe4"
EXPECTED = {
    "🟦️.ts": "56e08e6cc5748bd4508a84861065417a16e8c3d97399060bda6a04a950e21552",
    "🧬️schema/🔣️.json": "e1946f3763853fab82277ea7075f80c9fdd5bca418c34d27aaddcde8519b20c5",
    "🛬️materialise/🟦️.ts": "6bb46da35aaa52619f3d001adc3a3bd54531b08ec535de2fcdcba4bfe87df943",
}


def main():
    """🧪 Verify complete patch reconstruction, then run the managed TypeScript parser."""
    data = PATCH.read_bytes()
    if hashlib.sha256(data).hexdigest() != SHA256:
        raise ValueError("peer patch changed")
    m = runpy.run_path(str(HERE / "hold-peer-context.py"))
    m["PEER_DIGESTS"]["🛬️materialise/🟦️.ts"] = "71a7c8db76fa8b6bb70523842002d32ac5ad29d12e9a676219c7e5593d90fff8"
    apply = runpy.run_path(str(HERE / "native-hold-stage.py"))["apply"]
    text = data.decode()
    bodies = {}
    for part in filter(None, re.split(r"(?m)(?=^--- a/)", text)):
        lines = part.splitlines(keepends=True)
        before = lines[0].removeprefix("--- a/").rstrip("\n")
        if lines[1] != "+++ b/" + before + "\n":
            raise ValueError("invalid peer patch target")
        bodies[before] = lines[2:]
    paths = [(m["REPLICA"] / name).as_posix() for name in EXPECTED]
    if set(paths) != set(bodies):
        raise ValueError("unexpected peer validation scope")
    for path, content in m["read_peer"](paths):
        revised = apply(content.decode(), bodies[path])
        relative = Path(path).relative_to(m["REPLICA"]).as_posix()
        if hashlib.sha256(revised.encode()).hexdigest() != EXPECTED[relative]:
            raise ValueError("reconstruction differs from the published receipt")
        if path.endswith(".json"):
            json.loads(revised)
        else:
            subprocess.run(
                ["repo", "tools", "exec", "--light", "bun", "--", "-e",
                 'new Bun.Transpiler({loader:"ts"}).transformSync(await Bun.stdin.text());'],
                input=revised,
                text=True,
                capture_output=True,
                check=True,
                timeout=20,
            )
        print(relative, "reconstructed and parsed", flush=True)


if __name__ == "__main__":
    main()
