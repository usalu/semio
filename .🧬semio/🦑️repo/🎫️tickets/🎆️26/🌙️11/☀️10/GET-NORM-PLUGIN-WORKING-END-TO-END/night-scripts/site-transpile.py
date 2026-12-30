#!/usr/bin/env python3
"""🪄️ site-transpile.py <jco.js> transpile <component.wasm> -o <folder> …: jco transpile for components beyond its 32-bit memory. jco reads the hollow component of hollow-core.py and the emitted hollow core module is replaced by the real one. Other jco commands pass through.
See ./hollow-core.py
"""
import os
import pathlib
import subprocess
import sys
import tempfile

jco, *arguments = sys.argv[1:]
options = ["--import-bindings", "hybrid", "--no-nodejs-compat"]
if arguments[:1] != ["transpile"]:
    os.execvp("node", ["node", jco, *arguments, *options])
component = arguments[1]
folder = pathlib.Path(arguments[arguments.index("-o") + 1])
with tempfile.TemporaryDirectory(prefix=".hollow-", dir=os.path.dirname(os.path.abspath(component))) as scratch:
    hollow, core = (os.path.join(scratch, name) for name in ("hollow.wasm", "core.wasm"))
    subprocess.run([sys.executable, "-I", str(pathlib.Path(__file__).with_name("hollow-core.py")), "hollow", component, hollow, core], check=True)
    subprocess.run(["node", jco, "transpile", hollow, *arguments[2:], *options], check=True)
    data = pathlib.Path(hollow).read_bytes()
    emitted = [path for path in folder.glob("*.core*.wasm") if path.read_bytes() in data]
    hollowed = max(emitted, key=lambda path: path.stat().st_size)
    os.replace(core, hollowed)
    print(f"real core module restored: {hollowed.name} {hollowed.stat().st_size} bytes")
