"""usage: python3 -I local-hook.py on [snapshot]|off|status. With a snapshot path the plugin also loads without the variable and pins that
snapshot's imports to itself; servers rooted elsewhere are not touched. Adds to (or removes from) the installed @vitejs/plugin-react, which lives in the unreplicated
dependency cache, a hook that loads one more Vite plugin from the file named by SEMIO_VITE_STAND_IN. Without that variable nothing changes."""
import json, os, sys
here = os.path.dirname(os.path.abspath(__file__))
root = here[: here.index("/.🧬semio/")]
target = os.path.realpath(os.path.join(root, "node_modules/@vitejs/plugin-react/dist/index.js"))
begin, end = "\n/* semio-local-stand-in begin */\n", "/* semio-local-stand-in end */\n"
snapshot = os.path.realpath(sys.argv[2]) if len(sys.argv) > 2 else ""
hook = begin + """import { createRequire as semioStandInRequire } from "node:module";
const semioViteReact = viteReact;
viteReact = function (options) {
  const plugins = semioViteReact.call(this, options);
  const snapshot = __SNAPSHOT__;
  const file = process.env.SEMIO_VITE_STAND_IN ?? (snapshot ? __PLUGIN__ : undefined);
  return file ? [...plugins, ...semioStandInRequire(import.meta.url)(file).mediaRouteStandIn(snapshot)] : plugins;
};
""".replace("__SNAPSHOT__", json.dumps(snapshot)).replace("__PLUGIN__", json.dumps(os.path.join(here, "stand-in-plugin.mjs"))) + end
assert "/.cache/" in target, target
text = open(target, encoding="utf8").read()
clean = text.split(begin)[0] + text.split(end)[1] if begin in text else text
mode = sys.argv[1] if len(sys.argv) > 1 else "status"
if mode in ("on", "off"):
    assert "function viteReact(" in clean, "unexpected plugin-react layout"
    text = clean + hook if mode == "on" else clean
    with open(target + ".next", "w", encoding="utf8") as out:
        out.write(text)
    os.replace(target + ".next", target)
print("hook", "installed" if begin in text else "absent", "in", target)
