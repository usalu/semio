"""🧪 Run the captured Viewer through the actual guarded shell limit function."""
from pathlib import Path
from zipfile import ZipFile
import re
import sys

ticket=Path(__file__).resolve().parent
runner=ticket/'check-canvas-mounted-producer-dec13.py'
names=[arg.split('=',1)[1] for arg in sys.argv[1:] if arg.startswith('--candidate=')]
assert len(names)==1 and names[0].replace('-','').isalnum()
with ZipFile(ticket/'🗑️generated'/(names[0]+'.zip')) as archive:
    name,=(n for n in archive.namelist() if n.startswith('tree/') and n.endswith('🪀️view-panels/🖼️chrome-frame-and-main-window/🦀️.rs'))
    source=archive.read(name).decode()
    start=source.index('pub fn bounded_canvas_operator_limits(')
    stop=source.index('\n///',start)
    policy=source[start:stop]
assert 'layer_batch:items.min(MAX_LAYER_ACTIONS_PER_TURN)' in policy
assert 'const MAX_LAYER_ACTIONS_PER_TURN:usize=64' in policy
anchor='    use semio_renderer_wgpu_ui_engine::scene_interaction::CanvasMountedProducerLimits;\n'
assert policy.count(anchor)==1
policy=policy.replace(anchor,'').replace('semio_renderer_wgpu_ui_engine::scene_interaction::','')

def shell_limits_fixture(tests):
    begin=tests.index('fn limits()->CanvasMountedProducerLimits{')
    end=tests.index('\n}',begin)+2
    old=tests[begin:end]
    painter=re.search(r'painter:(CanvasMountedPainterSettings\{.*?\}),\n',old,flags=re.S)[1]
    fixture=policy+'\nfn limits()->CanvasMountedProducerLimits{\n'+f'    let painter={painter};\n'+'''
    let limits=bounded_canvas_operator_limits(STOCK,1<<28,painter).unwrap();
    assert_eq!(limits.layer_batch,64);
    assert_eq!(limits.native_work,100_000);
    assert_eq!(limits.native_demand.copy_bytes,65536);
    assert_eq!(limits.native_demand.release_bytes,1<<20);
    assert_eq!(limits.layers,4096);
    assert_eq!(limits.rasters,1024);
    assert_eq!(limits.painter.group_depth,4);
    limits
}
'''
    if '--deadline-fixture' in sys.argv:
        assert '--large-viewer' in sys.argv and '--diagnose' in sys.argv
        fixture+='\n'+(ticket/'check-canvas-shell-layer-deadline-dec13.rs').read_text()
    return tests[:begin]+fixture+tests[end:]

script=runner.read_text()
anchor='\nbody+=tests'
assert script.count(anchor)==1
exec(compile(script.replace(anchor,'\ntests=shell_limits_fixture(tests)'+anchor),str(runner),'exec'),
    {"__file__":str(runner),"shell_limits_fixture":shell_limits_fixture})
