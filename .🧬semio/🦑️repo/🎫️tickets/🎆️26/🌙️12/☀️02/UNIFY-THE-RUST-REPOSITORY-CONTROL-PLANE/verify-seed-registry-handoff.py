"""🤝 Verify the standalone Rust ingress with Python SHA-256 and real Bun."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
repo = next(parent for parent in ticket.parents if (parent / "Cargo.toml").is_file())
generated = ticket / "🗑️generated"
installer = repo / "🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/📥️install"
policy = json.loads((installer / "🧬️schema/🔣️.json").read_bytes())["const"]
cases = json.loads((installer / "🤝️handoff/🧪️tests/🔣️.json").read_bytes())
rustc, bun = map(lambda value: Path(value).resolve(), sys.argv[1:])
marker = "--semio-repo-registry-handoff="
original = b'{"contract":1,"fixture":"validated installation input"}\n'
changed = b'{"contract":1,"fixture":"modified"}\n'

with tempfile.TemporaryDirectory(prefix="hs-", dir=generated) as scratch:
    scratch = Path(scratch)
    root = scratch / "source café"
    wrong = scratch / "wrong"
    wrong.mkdir()
    document = root / policy["registry"]
    document.parent.mkdir(parents=True)
    nested = root / "child"
    nested_registry = nested / policy["registry"]
    nested_registry.parent.mkdir(parents=True)
    nested_registry.write_bytes(original)
    (nested / "package.json").write_text('{"workspaces":[]}')
    (nested / "📋️project.json").write_text('{}')
    entry = root / "entry.mjs"
    entry.write_text('process.stdout.write(JSON.stringify([process.env.SEMIO_WORKSPACE_ROOT, ...(process.env.CHECK_CHILD_REPO ? [Bun.which("repo")] : []), ...(process.env.CHECK_RUNTIME_PATH ? [process.env.PATH.split(process.platform === "win32" ? ";" : ":").filter(item => item === process.env.CHECK_RUNTIME_PATH).length] : []), ...process.argv.slice(2)]) + "\\n");\n')
    seed = scratch / ("repo.exe" if os.name == "nt" else "repo")
    digest = lambda content: hashlib.sha256(content).hexdigest()
    env = {**os.environ, "SEMIO_SEED_ROOT": str(root), "SEMIO_SEED_RUNTIME": str(bun), "SEMIO_SEED_BUILD": str(entry),
           "SEMIO_SEED_REGISTRY": policy["registry"], "SEMIO_SEED_REGISTRY_SHA256": digest(original)}
    subprocess.run([rustc, "--edition=2024", "--crate-name=repo_seed", installer / "🦀️.rs", "-o", seed], env=env, check=True, timeout=60)
    caller = scratch / "caller" / seed.name
    caller.parent.mkdir()
    os.link(seed, caller)
    for vector in cases:
        document.unlink(missing_ok=True)
        content = {"changed": changed, "changed-with-new-proof": changed, "malformed": b"{"}.get(vector["registry"], original)
        if vector["registry"] == "symlink":
            target = scratch / "registry.json"
            target.write_bytes(original)
            document.symlink_to(target)
        elif vector["registry"] != "missing":
            document.write_bytes(content)
        env = {key: value for key, value in os.environ.items() if key not in {"SEMIO_WORKSPACE_ROOT", "REPO_ROOT"}}
        root_for_proof = wrong if vector["marker"] == "wrong-root" else root
        checksum = ("0" * 64 if vector["marker"] == "stale" else digest(changed if vector["registry"] == "changed-with-new-proof" else original))
        enc = json.dumps({"root":str(root_for_proof),"sha256":checksum}, ensure_ascii=False, separators=(",",":"))
        if vector["marker"] == "duplicate-field":
            enc = enc.replace('"root":', '"root":"shadow","root":', 1)
        elif vector["marker"] == "malformed":
            enc = "{"
        proof = marker + enc
        args = [] if vector["marker"] == "direct" else [proof]
        if vector["marker"] == "duplicate":
            args.append(proof)
        if vector["marker"] == "misplaced":
            args.insert(0,"tools")
        args.extend({"inline":["--repo="+str(root)], "separate":["--repo", str(root)], "relative":["--repo=."], "wrong":["--repo", str(wrong)], "twice":["--repo", str(root), "--repo="+str(root)]}.get(vector["selector"], []))
        if vector["selector"] == "environment":
            env["SEMIO_WORKSPACE_ROOT"] = str(wrong)
        operands = ["opaque", "--", "--保留", "two words"]
        if vector.get("route") == "script":
            args.append(str(entry))
        expected = [str(root), *([] if vector.get("route") == "script" else ["repo"]), *operands]
        if "reentry" in vector:
            env["PATH"] = str(caller.parent)+os.pathsep+env["PATH"]
            env["CHECK_CHILD_REPO"] = "1"
            expected.insert(1,str(seed if vector["reentry"]=="bootstrap" else caller))
            assert shutil.which("repo",path=env["PATH"])==str(caller)
        if "runtimeCopies" in vector:
            env["CHECK_RUNTIME_PATH"] = str(bun.parent)
            env["PATH"] += os.pathsep+os.pathsep.join([str(bun.parent)]*2)
            expected.insert(2, vector["runtimeCopies"])
        cwd = {"cwd": wrong, "nested": nested}.get(vector["selector"], root)
        result = subprocess.run([seed, *args, *operands], cwd=cwd, env=env, text=True, capture_output=True, timeout=10)
        assert result.returncode == vector["exit"], (vector, result)
        if result.returncode == 0:
            assert json.loads(result.stdout) == expected, (vector, result.stdout)
        else:
            assert not result.stdout and "registry" in result.stderr.lower(), (vector, result)
        print(vector["name"], result.returncode)
