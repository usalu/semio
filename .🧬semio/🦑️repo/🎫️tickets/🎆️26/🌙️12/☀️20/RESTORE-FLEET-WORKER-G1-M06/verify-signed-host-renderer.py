import os
import pathlib
import plistlib
import subprocess

root = pathlib.Path.cwd()
source = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🗺️topology/📜️script.ts"
placeholder = "__WORKER_HOME__"
host_suffix = "/Library/Application Support/semio/fleet/host/SemioFleetHost.app/Contents/MacOS/SemioFleetHost"
boot_suffix = "/Library/Application Support/semio/fleet/entry/boot.sh"

def render(part):
    stdout = subprocess.run(
        ["repo", "tools", "exec", "--light", "bun", "--", str(source), "worker-service",
         "--group", "g1", "--platform", "macos", "--part", part],
        check=True, capture_output=True, timeout=25,
        env={**os.environ, "SEMIO_REPO_SELF_REINSTALL": "off"},
    ).stdout
    return plistlib.loads(stdout[stdout.index(b"<?xml"):stdout.index(b"</plist>") + len(b"</plist>")])

replica = render("definition")
assert replica["Label"] == "tech.semio.fleet.replica"
assert replica["ProgramArguments"] == [placeholder + host_suffix, "/bin/sh", placeholder + boot_suffix, "run"]
assert replica["RunAtLoad"] and replica["KeepAlive"]
for part in ("compact-definition", "status-definition"):
    assert render(part)["ProgramArguments"][0] == placeholder + host_suffix

installed = pathlib.Path.home() / "Library/LaunchAgents/tech.semio.fleet.replica.plist"
old = plistlib.loads(installed.read_bytes())
args = [item.replace(placeholder, str(pathlib.Path.home())) for item in replica["ProgramArguments"]]
assert args[1:] == old["ProgramArguments"]
print("Python plistlib verified the three worker roles, the original replica command and the launch policy")
