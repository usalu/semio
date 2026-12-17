#!/usr/bin/env python3
"""🧪 Prepare a linked window-crate test on the captured Canvas2d adapter."""
from pathlib import Path

ticket = Path(__file__).parent
source = (ticket / "check-canvas-borrowed-graph-dec12.py").read_text()
source = source.replace("canvas-borrowed-lanes-dec12.zip", "canvas-borrowed-lanes-r2-dec12.zip")
source = source.replace("3574114da1dac83424f977614880595b0aa752783e0505b47895d8db4d43924e", "af8a48620538622a8159898f688a075dbcaa503971dd8963a43cebd93c2dbbb1")
marker = 'sys.argv = [str(ticket / "check-staged-draw-graph.py"), str(generated / "draw-materialize-focused-graph.json"),'
assert source.count(marker) == 1
extra = '''test_path = checkout / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🧪️tests/🚚️scene-resources/🦀️.rs"
test_path = test_path.resolve()
for fixture in ("🔣️.json", "canvas.json"):
    token = "include_str!(" + json.dumps(fixture, ensure_ascii=False) + ")"
    actual = "include_str!(" + json.dumps(str(test_path.parent / fixture), ensure_ascii=False) + ")"
    assert token in staged[test_path]
    staged[test_path] = staged[test_path].replace(token, actual)
once('    response = output / f"{name}-{tag}.rsp"', """    if name == 'semio_plugin_window_transient':
        args = [arg for arg in args if arg != '--crate-type=lib' and not arg.startswith('--emit=')]
        args += ['--test', '--emit=link', '-o', str(output / 'canvas-window-test')]
        cache = checkout / '.cache/b/r/m/u/l/p43afb/debug/build'
        macro, = (cache / 'semio-framework-async-macros').glob('*/out/libsemio_framework_async_macros-*.dylib')
        trace, = (cache / 'semio-framework-trace').glob('*/out/libsemio_framework_trace-*.rlib')
        args += ['--extern', f'semio_framework_async_macros={macro}', '--extern', f'semio_framework_trace={trace.with_suffix(".rmeta")}', '--extern', f'semio_framework_trace={trace}']
    response = output / f\"{name}-{tag}.rsp\"
""")
os.environ["DRAW_GRAPH_LINK_ALL"] = "1"
'''
source = source.replace(marker, extra + marker)
source = source.replace('"cbabi-plan" if plan_only else "cbabi-"', '"cbtest-plan" if plan_only else "cbtest-"')
source += '''\nif not plan_only:\n    import subprocess\n    binary = output / "canvas-window-test"\n    assert binary.is_file()\n    for case in ("borrowed_canvas_two_lanes_bind_requests_and_preserve_matching_sources", "borrowed_canvas_pages_match_the_owned_reference_and_reject_bad_intervals", "addressed_raster_pages_keep_the_same_inline_layers_and_scene_manifest"):\n        result = subprocess.run([str(binary), case, "--nocapture", "--test-threads=1"], text=True, capture_output=True, timeout=120, check=True)\n        print(result.stdout, flush=True)\n        assert "1 passed; 0 failed" in result.stdout, (case, result.stdout, result.stderr)\n'''
(ticket / "run-canvas-borrowed-test-dec12.py").write_text(source)
