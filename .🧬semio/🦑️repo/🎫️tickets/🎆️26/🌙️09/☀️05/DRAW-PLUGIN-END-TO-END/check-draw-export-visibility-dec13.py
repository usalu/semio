"""🧪 Replay the staged Draw Trace visibility regression with the actual native SVG writer."""

import hashlib
import os
from pathlib import Path
import re
import sys
import zipfile

ticket = Path(__file__).resolve().parent
generated = ticket / '🗑️generated'
out = generated / 'xr'
out.mkdir(exist_ok=True)
stage = generated / 'draw-canvas-frame-validation-parity-dec13.zip'
assert hashlib.sha256(stage.read_bytes()).hexdigest() == '467b6ef1f957215d65987561ffa6d475701db7dc0cfbbf93df4d225d8786e9f2'
os.environ['DRAW_JOINT_SVG_STAGE'] = str(generated / 'draw-svg-funded-png-writer-dec12.zip')
os.environ.pop('DRAW_JOINT_SVG_MEDIUM', None)
os.environ['RUST_MIN_STACK'] = '8388608'
sys.dont_write_bytecode = True

with zipfile.ZipFile(stage) as archive:
    for folder, filename in [('📋️prepare', 'prepare.rs'), ('🔀️booleans', 'booleans.rs')]:
        entry, = [name for name in archive.namelist() if name.endswith(f'/{folder}/🦀️.rs')]
        content = archive.read(entry)
        (out / filename).write_bytes(content)
        print(filename, hashlib.sha256(content).hexdigest(), flush=True)

def read(name):
    """📖 Load a checked-in fixture or retained test input."""
    return (ticket / name).read_text()

def replace(source, old, new):
    """🎯 Require a unique anchor before adapting the harness."""
    assert source.count(old) == 1, old
    return source.replace(old, new)

build = read('build-trace-joint-scene-dec12.py')
build = build.replace(str(generated / 'trace-joint'), str(out)).replace('/Volumes/draw-trace-joint', str(out))
build = replace(build, 'stage/"tree"/tree/"📋️prepare/🦀️.rs"', 'stage/"prepare.rs"')
build = replace(build, 'candidate=stage/"tree"/tree/rel', 'candidate=stage/"booleans.rs"')
build = replace(build, '[str(rust),', '["repo","tools","exec","--light","rustc","--",')
exec(compile(build + '\nrun.check_returncode()\n', 'draw-export-scene', 'exec'), {'__file__': __file__})

run = read('trace-joint-proof-dec12.py')
run = replace(run, "generated / 'trace-joint'", f'Path({str(out)!r})')
run = replace(run, "generated / 'draw-hidden-trace-selector-integrated-dec12.zip'", f'Path({str(stage)!r})')
run = run.replace('/Volumes/draw-trace-joint', str(out))
run = replace(run, '[str(rust),', '["repo","tools","exec","--light","rustc","--",')
run = replace(run, 'for key, pattern in [', "for key, pattern in [('semio_framework_pixels','semio-framework-pixels/*/out/*.rmeta'),('semio_framework_value_paged_list','semio-framework-value-paged-list/c768ce93836de3bd/out/*.rmeta'),")
extra = read('test-draw-selector-wide-dec12.rs')
extra = extra[extra.index('    use semio_framework_pixels'):].split('\n    fn cancel_scoped_vector', 1)[0] + '\n    fn cancel_scoped_vector' + extra.split('\n    fn cancel_scoped_vector', 1)[1]
extra = replace(extra, '        let inline = fixture();', '''        for visibility in [Some(true), Some(false), None] {
            scoped_blob_export(visibility);
        }
    }

    fn scoped_blob_export(visibility: Option<bool>) {
        use semio_s_artifact_draw_drawing_scene::{booleans::DocumentBooleanLimits, trace::DocumentTraceLimits};
        let inline = fixture();''')
extra = replace(extra, '        let mut document = serde_json::to_value(&inline).unwrap();', '''        let mut document = serde_json::to_value(&inline).unwrap();
        if let Some(visible) = visibility {
            let layers = document["layers"].as_array_mut().unwrap();
            let outer = layers.remove(0);
            let mut trace = outer["children"][0]["children"][0].clone();
            trace["visible"] = json!(visible);
            layers.insert(0, trace);
            layers.last_mut().unwrap()["children"][0] = json!("traced");
        }''')
extra = replace(extra, 'node.id == "traced" && !node.visible', 'node.id == "traced" && node.visible == visibility.unwrap_or(false)')
extra = replace(extra, '            funds.close_owned(plan);', '''            let prefix = match visibility {
                Some(true) => "direct-visible",
                Some(false) => "direct-hidden",
                None => "nested-hidden",
            };
            export_resolved_svg(plan, cap, &mut funds, prefix);''')
writer_test = read('test-draw-selector-svg-dec12.rs').replace('SVG_OUTPUT', str(out))
writer_test = replace(writer_test, 'funds: &mut funding::Wallet) {', 'funds: &mut funding::Wallet, fixture: &str) {')
writer_test = replace(writer_test, '        let fixture = if medium { "medium" } else { "scoped" };\n', '')
fixture = next(n for n in zipfile.ZipFile(stage).namelist() if n.endswith('/📋️prepare/🦀️.rs'))
scene = Path(fixture.removeprefix('tree/')).parent.parent
fixture = scene.parent.parent / '🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🎬️vector/🔣️.json'
extra = extra.replace('FIXTURE', str(fixture.resolve())) + writer_test
hook = "with (out/'selector.rs').open('a') as f: f.write(test)"
run = replace(run, hook, f"test = test.rstrip()[:-1] + {extra!r} + '\\n}}\\n'\n{hook}")
exec(compile(run, 'draw-export-replay', 'exec'), {'__file__': __file__})
