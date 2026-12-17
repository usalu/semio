"""🔬 Link the original slot constructor against the original retained tree."""
from pathlib import Path
from zipfile import ZipFile
import sys
p=Path(__file__).resolve().parent
runner=p/"check-canvas-frame-layout-witness-real-tree-dec13.py"
script=runner.read_text()
script=script.replace('("semio-ui-retained-tree-tree", "semio-ui-declaration", "semio-ui-locale")','("semio-ui-retained-tree-tree", "semio-ui-declaration", "semio-ui-locale", "semio-ui-arena", "semio-ui-theme", "semio-ui-action", "semio-ui-contract")')
script=script.replace('args += ["--extern",crate+"="+str(artifact)]','args += ["--extern",("ui_contract" if package=="semio-ui-contract" else crate)+"="+str(artifact)]')
script=script.replace('str(ticket/"check-canvas-frame-layout-witness-real-tree-dec13.rs")','str(fixture)')
anchor='        target=scratch/("tree-caller.exe"'
insert="""        with ZipFile(out/(name+".zip")) as archive:
            path=next(n for n in archive.namelist() if n.endswith("scene_slots/🦀️.rs"))
            original=archive.read(path).decode()
        types=original[original.index("/// 🎒️ A `SceneSlot`"):original.index("/// 🪟️ Intersects scene paint")]
        function=original[original.index("pub fn scene_slot_for_node"):original.rindex("#[cfg(",0,original.index("fn collect_scene_slots_node"))]
        fixture=scratch/"real_slot.rs"
        fixture.write_text((ticket/"check-canvas-real-slot-dec13.rs").read_text().replace("// SLOT_SOURCE",types+function))
"""
assert script.count(anchor)==1
script=script.replace(anchor,insert+anchor)
sys.argv=[str(runner),'wgpu-mounted-canvas-managed-grant-liveness-dec13','--link-caller']
exec(compile(script,str(runner),'exec'),{'__file__':str(runner)})
