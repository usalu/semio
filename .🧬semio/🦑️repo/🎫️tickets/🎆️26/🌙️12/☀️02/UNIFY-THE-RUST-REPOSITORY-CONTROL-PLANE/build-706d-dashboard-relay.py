"""🔌 Build the reconnect driver against its matching sealed terminal protocol."""
from hashlib import file_digest
import json
import os
from pathlib import Path
import subprocess

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
routes = generated / "routes"
checkout = Path.cwd()
source = checkout / ".cache/s/706d83b4acab"
cut = "706d83b4acab0bc6c99ffc3162c16d932a1f7f9dcdb9486b0cb6c2f45bf76b56"
receipt = routes / "706d-dashboard-relay-driver.json"
plan = json.loads(os.environ["SEMIO_HOST_CAPACITY_PLAN"])
assert plan["id"] == os.environ["SEMIO_HOST_CAPACITY_GRANT"]


def digest(path):
    """🔏️ Witness each physical driver input and executable."""
    with path.open("rb") as stream:
        return file_digest(stream, "sha256").hexdigest()


rows = source / ".snapshot.rows"
witness = {rows: cut}
assert digest(rows) == cut
seal = {name: fields[0] for kind, name, *fields in
        (line.split("\t") for line in rows.read_text().splitlines()) if kind == "f"}
terminal, relay = (next(source.glob("🧰*/🛍*/🦑*/🔨*/🎛️dashboard/🧪️tests/🧭️journeys/" + part + "/*.rs"))
                   for part in ("🖥️terminal", "📡️relay"))
for module in (terminal, relay):
    witness[module] = seal[module.relative_to(source).as_posix()]
compiler = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"
witness[compiler] = "939289c7771f14193a29e272e2198014e55417ea0b9f3836a1c1faa09b7fde06"
authored = ticket / "dashboard-real-task-reconnect.rs"
keyboard = ticket / "dashboard-real-task-pty.rs"
spec = routes / "dashboard-66c-load-driver.json"
for path in (authored, keyboard, spec, Path(__file__)):
    witness[path] = digest(path)
libraries = json.loads(spec.read_bytes())["deps"]
arguments = []
for name in ("portable_pty", "vt100", "serde_json"):
    row = libraries[name]
    library = checkout / row["path"]
    witness[library] = row["sha256"]
    arguments += ["--extern", f"{name}={library}"]
assert all(digest(path) == expected for path, expected in witness.items())
driver_source = generated / "dashboard-706d-reconnect.rs"
driver = generated / "dashboard-706d-reconnect"
authored_rows = authored.read_text().splitlines(keepends=True)
assert authored_rows[1].strip() == "mod terminal;" and authored_rows[3].strip() == "mod relay;"
authored_rows[0] = f'#[path = "{terminal}"]\n'
authored_rows[2] = f'#[path = "{relay}"]\n'
driver_source.write_text("".join(authored_rows))
witness[driver_source] = digest(driver_source)
subprocess.run([compiler, "--test", "--edition=2024", "-A", "dead_code", "--crate-name", "dashboard_reconnect",
                *arguments, "-L", f"dependency={library.parent}", driver_source, "-o", driver], check=True)
keyboard_source = generated / "dashboard-706d-keys.rs"
keyboard_binary = generated / "dashboard-706d-keys"
keyboard_rows = keyboard.read_text().splitlines(keepends=True)
assert keyboard_rows[1].strip() == "mod terminal;"
keyboard_rows[0] = f'#[path = "{terminal}"]\n'
keyboard_source.write_text("".join(keyboard_rows))
witness[keyboard_source] = digest(keyboard_source)
subprocess.run([compiler, "--edition=2024", "-A", "dead_code", "--crate-name", "dashboard_keys",
                *arguments, "-L", f"dependency={library.parent}", keyboard_source, "-o", keyboard_binary], check=True)
assert all(digest(path) == expected for path, expected in witness.items())
record = {"sourceDigest": cut, "driver": str(driver), "sha256": digest(driver),
          "keys": {"driver": str(keyboard_binary), "sha256": digest(keyboard_binary)},
          "inputs": {str(path): expected for path, expected in witness.items()}}
receipt.write_text(json.dumps(record, ensure_ascii=False, indent=2))
print(json.dumps(record))
