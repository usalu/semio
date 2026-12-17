"""🧪 Run neutral artboards and the bounded mounted lifecycle against the stage."""
from pathlib import Path
import sys

ticket = Path(sys.argv[1]).resolve()
runner = ticket / "run-mounted-in-place-vector-seam-native-dec12.py"
code = runner.read_text()
needle = "    names=set(dependency_names(manifest))|set(other)"
externs = '    if crate.endswith("_mounted"):\n        names |= {"semio-framework-value-paged-list"'
assert code.count(externs) == 1
code = code.replace(externs, externs + ',"semio-framework-value-snapshot-read"')

assert code.count(needle) == 1
code = code.replace(needle, """    if os.environ.get("DRAW_ARTBOARD_REUSE") == "1" and not crate.endswith("_mounted"):
        if crate.endswith("_scene"):
            key = next(member for member in z.namelist() if member.endswith("/📋️prepare/🦀️.rs"))
            assert hashlib.sha256(z.read(key)).hexdigest() == "d9542b629eae778adf2058e58bc43461d019d26c9d74aaaec6e9f02955c54cb9"
        existing = out / f"lib{crate}.rlib"
        expected = {"semio_s_artifact_draw_drawing_scene":"a3c82a1189bb1bb6cb2bb436643c143bf3cc19a180ab8d0bf6c949e3a3d11a83",
                    "semio_s_artifact_draw_drawing_scene_paint":"b5c4acf9b20076133188bd8826ca39bc76ed3be193eef658a856cef2cce7aa3b"}
        if archive.name in ("draw-artboard-paired-work-dec12.zip","draw-artboard-paired-framing-dec12.zip","draw-artboard-paired-lane-dec12.zip"):
            expected = {"semio_s_artifact_draw_drawing_scene":"d2d17996d99b9c1e76756e966ace3f591a8c10ef486d0ba984172e0823b5ba9c",
                        "semio_s_artifact_draw_drawing_scene_paint":"e1371df6c9eec9f9bee5c1e5e45c5244d1536ebbebef10152c71083240943a5b"}
        assert hashlib.sha256(existing.read_bytes()).hexdigest() == expected[crate]
        overrides[crate] = existing
        return
""" + needle)
needle = "    overrides[crate]=dest"
assert code.count(needle) == 1
code = code.replace(needle, """    if crate.endswith("_mounted") and archive.name in ("draw-artboard-paired-work-dec12.zip","draw-artboard-paired-framing-dec12.zip","draw-artboard-paired-lane-dec12.zip"):
        for pattern,count in [("mounted_viewer_pair_",4),("mounted_viewer_paired_lane_gate_",1)]:
            run = subprocess.run([str(dest),pattern,"--nocapture","--test-threads=1"], check=True, timeout=120, capture_output=True, text=True, env={**os.environ,"RUST_MIN_STACK":"8388608","CARGO_MANIFEST_DIR":str(manifest.parent),"DRAW_VIEWER_PAIR_CASES":str(ticket/"viewer-paired-lane-cases-dec12.json")})
            print(run.stdout, flush=True)
            assert f"{count} passed;" in run.stdout
""" + needle)
needle = '        subprocess.run([str(dest),"mounted_activation_hydration_"'
assert code.count(needle) == 1
code = code.replace(needle, '''        subprocess.run([str(dest),"artboard_metered_","--nocapture","--test-threads=1"], check=True, timeout=120, env={**os.environ,"RUST_MIN_STACK":"8388608","CARGO_MANIFEST_DIR":str(manifest.parent),"DRAW_ARTBOARD_METERED_CASES":str(ticket/"artboard-metered-cases-dec12.json")})
''' + needle)
needle = '    tests.write_text(code)'
assert code.count(needle) == 1
code = code.replace(needle, '''    code += (ticket/"artboard-owned-native-dec12.rs").read_text()
    code += (ticket/"artboard-owned-peer-cases-native-dec12.rs").read_text()
    if archive.name in ("draw-artboard-paired-work-dec12.zip","draw-artboard-paired-framing-dec12.zip","draw-artboard-paired-lane-dec12.zip"):
        code += (ticket/"viewer-paired-parent-native-dec12.rs").read_text()
        code += (ticket/"viewer-paired-lane-gate-native-dec12.rs").read_text()
''' + needle)
exec(compile(code, str(runner), "exec"), {"__name__":"__main__"})
