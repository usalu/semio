"""🌐 Check the served BRep byte identities, a repeated edit, and nine authored meshes."""
import os
from pathlib import Path
import subprocess
import sys
import time

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
package = generated / (sys.argv[1] if len(sys.argv) > 1 else "native-brep-module")
label = "brep-warm" if package.name.endswith("-current") else "brep-current"
environment = dict(os.environ, SEMIO_LANGUAGE="en", GEOMETRY_PREVIEW_URL=os.environ.get("GEOMETRY_PREVIEW_URL", "http://127.0.0.1:6024"), GEOMETRY_ROUND_UNITS="4096")
scene_names = ["hexagonal-mushroom-column", "rectangle-extrude-volume", "face-sweep-extrude", "box-shell-preview", "box-fillet-preview", "sphere-box-fuse", "sphere-cut-with-torus", "mesh-workbench", "rectangle-wire-preview"]
command = ["repo", "tools", "exec", "--light", "bun", "--", str(ticket / "compiled-brep-browser.mjs")]
while not (package / "🧾️native-compiler-evidence.json").is_file():
    time.sleep(5)
for attempt in range(30):
    with (generated / f"{label}-origin-6024.log").open("w") as out:
        checked = subprocess.run([sys.executable, ticket / "verify-served-brep.py", package, environment["GEOMETRY_PREVIEW_URL"]], stdout=out, stderr=subprocess.STDOUT)
    if checked.returncode == 0:
        break
    time.sleep(3)
else:
    sys.exit(1)
codes = []
for name, config in [("height", {"GEOMETRY_BREP_SCENE":"mushroom"}), ("matrix", {"GEOMETRY_SCENES":",".join(scene_names), "GEOMETRY_VERIFY_SOLID":"1"})]:
    with (generated / f"{label}-{name}-browser.log").open("w") as out:
        run = subprocess.run(command, env=dict(environment, **config), stdout=out, stderr=subprocess.STDOUT)
    codes.append(run.returncode)
    print(name, run.returncode, flush=True)
sys.exit(any(codes))
