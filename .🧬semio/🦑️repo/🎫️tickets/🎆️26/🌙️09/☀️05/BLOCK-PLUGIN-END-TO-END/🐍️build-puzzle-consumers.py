"""🧩 Build the current browser descriptor and its three Puzzle release consumers."""
import os
import subprocess

environment = {
    **os.environ,
    "SEMIO_STATIC_SITE": "1",
    "SEMIO_LANGUAGE": "en",
    "SEMIO_BUILD_MODE": "release",
}
environment.pop("SEMIO_REPO_SEAL", None)
for arguments in (
    ("components", "describe", "puzzle", "--profile", "release", "--facet", "browser"),
    ("dev", "browser-build", "puzzle2d", "release"),
    ("dev", "browser-build", "puzzle3d", "release"),
    ("dev", "browser-build", "puzzle5d", "release"),
):
    command = ["repo", "./📜️script.ts", *arguments]
    print("Starting", *command, flush=True)
    subprocess.run(command, env=environment, check=True)
