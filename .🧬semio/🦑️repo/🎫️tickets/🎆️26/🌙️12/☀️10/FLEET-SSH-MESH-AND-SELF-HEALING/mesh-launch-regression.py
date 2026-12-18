from pathlib import Path
import os
import subprocess
import tempfile

ticket = Path(__file__).resolve().parent
repo = next(path for path in ticket.parents if (path / ".git").exists())
mesh = repo / "🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs"
generator = 'import {meshLaunchScriptsV1} from ' + repr(mesh.as_uri()) + '; process.stdout.write(meshLaunchScriptsV1()["mesh.sh"]);'
result = subprocess.run(["repo", "tools", "exec", "bun", "--", "-e", generator], cwd=repo, capture_output=True, text=True, timeout=30, check=True)
body = result.stdout[result.stdout.index("#!/bin/sh"):]
if "\nRun " in body:
    body = body.split("\nRun ", 1)[0] + "\n"
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as scratch:
    root = Path(scratch)
    mesh_home = root / "installed"
    mesh_home.mkdir()
    source = root / "worktree" / "🧩️gate-closure"
    source.mkdir(parents=True)
    (source / "🟨️.mjs").touch()
    log = root / "invocations"
    runtime = root / "runtime"
    runtime.write_text('#!/bin/sh\nprintf "%s\\n" "$1" >> "$MESH_TEST_LOG"\n')
    runtime.chmod(0o700)
    (mesh_home / "runtime").write_text(str(runtime))
    (mesh_home / "origin.json").write_text('{"source":"' + str(source.parent) + '"}')
    launcher = mesh_home / "mesh.sh"
    launcher.write_text(body)
    subprocess.run(["/bin/sh", "-n", launcher], check=True)
    subprocess.run(["/bin/sh", launcher, "serve"], timeout=3, check=True, env={**os.environ, "MESH_TEST_LOG": str(log)})
    assert log.read_text().splitlines() == [str(mesh_home / "mesh.mjs")], log.read_text()
    print("POSIX launch starts the installed gate without running code from the worktree")

    home = root / "home"
    managed = home / "Library/Caches/semio/runtimes/bun/pin/bun"
    checkout = home / "Documents/semio/.cache/b/t/m/bun/pin/bun"
    for binary, outcome in ((managed, "managed"), (checkout, "checkout")):
        binary.parent.mkdir(parents=True, exist_ok=True)
        binary.write_text('#!/bin/sh\nprintf "%s\\n" "' + outcome + '" >> "$MESH_TEST_LOG"\n')
        binary.chmod(0o700)
    log.unlink()
    (mesh_home / "runtime").write_text(str(checkout))
    subprocess.run(["/bin/sh", launcher, "serve"], timeout=3, check=True, env={**os.environ, "HOME": str(home), "MESH_TEST_LOG": str(log)})
    assert log.read_text().splitlines() == ["managed"], log.read_text()
    print("POSIX launch chooses the matching managed runtime outside Documents")
