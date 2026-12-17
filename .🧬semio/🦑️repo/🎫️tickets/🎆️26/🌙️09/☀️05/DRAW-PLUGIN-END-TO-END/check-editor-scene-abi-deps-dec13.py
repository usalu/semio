"""🔬 Recheck the Editor dependencies whose native scene types changed."""
from hashlib import sha256
from pathlib import Path
import json
import os
import sys

ticket = Path(__file__).parent.resolve()
generated = ticket / "🗑️generated"
checkout = Path.cwd()
artifacts = generated / "ec"
names = {
    "semio_s_artifact_draw_drawing_scene": ".rlib",
    "semio_s_artifact_draw_drawing_scene_paint": ".rlib",
    "semio_s_artifact_draw_drawing_scene_mounted": ".rmeta",
    "semio_s_artifact_draw_drawing_editor_tool": ".rmeta",
}
prebuilt = {name: artifacts / ("lib" + name + suffix) for name, suffix in names.items()}
assert all(path.is_file() for path in prebuilt.values())
pins = json.loads((generated/"editor-ec-resume-pins-dec13.json").read_text())
for name,digest in pins.items():
    path=artifacts/("lib"+name+".rmeta")
    assert sha256(path.read_bytes()).hexdigest()==digest
    prebuilt[name]=path

print(json.dumps({key: sha256(value.read_bytes()).hexdigest() for key,value in prebuilt.items()}), flush=True)
runner = ticket / "check-staged-draw-graph.py"
code = runner.read_text()

def once(old, new):
    global code
    assert code.count(old) == 1, old[:120]
    code = code.replace(old, new)

once('rustc = subprocess.check_output(["rustup", "which", "--toolchain", "nightly-2026-07-20", "rustc"], text=True).strip()',
     'rustc = ["repo","tools","exec","--light","rustc","--"]')
once('args = [rustc, "--cap-lints=allow"', 'args = [*rustc, "--cap-lints=allow"')
once('    name = unit["name"]\n    entries =', '    name = unit["name"]\n    if name in prebuilt: return prebuilt[name]\n    entries =')
once('if unit["name"] in live_crates:', 'if unit["name"] in live_crates or unit["name"] in prebuilt:')
once('print(build(root["id"]), flush=True)', '''for dep in root["dependencies"]:
    if overlay_needed(dep["unit"]):
        print(build(dep["unit"]),flush=True)''')
start = code.index("@cache\ndef overlay_needed(")
end = code.index("@cache\ndef build(", start)
code = code[:start] + '''@cache
def overlay_needed(unit_id):
    unit = units[unit_id]
    return unit["name"] in prebuilt or any(
        overlay_needed(dep["unit"]) for dep in unit["dependencies"]
        if dep["unit"] in units and units[dep["unit"]]["kind"] == "library"
    )

''' + code[end:]
once("    use_stdin = edited_path(entry)", "    use_stdin = False")
once("    result = subprocess.run(args, input=rewritten(entry) if use_stdin else None, text=True, env=env)", '''    response = output / (name + ".rsp")
    response.write_text(chr(10).join(args[len(rustc):]) + chr(10))
    result = subprocess.run([*rustc,"@" + str(response)], text=True, env=env)''')
once("    externs = []", """    externs = []
    if name == "semio_s_artifact_draw_drawing_write":
        alias = "semio_s_artifact_draw_drawing_scene_mounted"
        assert alias not in dependencies
        assert "semio-s-artifact-draw-drawing-scene-mounted = {" in manifest.read_text()
        externs.extend(("--extern",f"{alias}={prebuilt[alias]}"))""")
os.environ["DRAW_GRAPH_LIVE_CRATES"] = ""
os.environ["DRAW_GRAPH_LINK_CRATES"] = ""
os.environ["DRAW_GRAPH_EXTERNALS"] = "{}"
sys.argv = [str(runner), str(generated / "draw-materialize-focused-graph.json"), str(checkout / ".cache/b/r/m/u/l/p43afb"), str(artifacts), "semio_s_artifact_draw_drawing_editor"]
exec(compile(code, str(runner), "exec"), {"prebuilt":prebuilt,"__name__":"__main__"})
