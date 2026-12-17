"""🧪 Run neutral artboards and the bounded mounted lifecycle against the stage."""
from pathlib import Path
import sys

ticket = Path(sys.argv[1]).resolve()
runner = ticket / "run-mounted-in-place-vector-seam-native-dec12.py"
code = runner.read_text()
needle = "    names=set(dependency_names(manifest))|set(other)"
assert code.count(needle) == 1
code = code.replace(needle, """    if os.environ.get("DRAW_ARTBOARD_REUSE") == "1" and not crate.endswith("_mounted"):
        if crate.endswith("_scene"):
            key = next(member for member in z.namelist() if member.endswith("/📋️prepare/🦀️.rs"))
            assert hashlib.sha256(z.read(key)).hexdigest() == "3eb9cd21755a4c61693aef1b4a73cdb46f3a20b5a1cb9f2b6e34f72c185c9c6c"
        existing = out / f"lib{crate}.rlib"
        expected = {"semio_s_artifact_draw_drawing_scene":"9f0d1cb116e37aa50ef635550dd3c6ea1dbab61930a35f1b81ecd1870d228000",
                    "semio_s_artifact_draw_drawing_scene_paint":"1708251d70b90f9b70d70e4a6daa2fdf6547ebd1e2b07e787389e808203bea0a"}
        assert hashlib.sha256(existing.read_bytes()).hexdigest() == expected[crate]
        overrides[crate] = existing
        return
""" + needle)
needle = '        subprocess.run([str(dest),"mounted_activation_hydration_"'
assert code.count(needle) == 1
code = code.replace(needle, '''        subprocess.run([str(dest),"artboard_metered_cases_complete_with_sixteen_work","--nocapture","--test-threads=1"], check=True, timeout=120, env={**os.environ,"RUST_MIN_STACK":"8388608","CARGO_MANIFEST_DIR":str(manifest.parent),"DRAW_ARTBOARD_METERED_CASES":str(ticket/"artboard-metered-cases-dec12.json")})
''' + needle)
needle = '    tests.write_text(code)'
assert code.count(needle) == 1
code = code.replace(needle, '    code += (ticket/"artboard-metered-native-dec12.rs").read_text()\n' + needle)
exec(compile(code, str(runner), "exec"), {"__name__":"__main__"})
