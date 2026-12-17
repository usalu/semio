"""🧪 Exercise viewport custody under the real linked original Source runner."""
from pathlib import Path

ticket=Path(__file__).resolve().parent
runner=ticket/'check-canvas-frame-grouped-held-linked-dec13.py'

def instrument_viewport(source):
    anchor="body+=(ticket/'check-canvas-frame-grouped-pieces-dec13.rs').read_text()"
    assert source.count(anchor)==1
    source=source.replace(anchor,"load_viewport=run_path(str(ticket/'check-canvas-viewport-fixture-support-dec13.py'))\nwith ZipFile(candidate) as archive:\n    body+=load_viewport['viewport_pieces'](ticket,archive,member)",1)
    anchor="        result.check_returncode()"
    assert source.count(anchor)==1
    return source.replace(anchor,anchor+"\n        load_viewport['oracle'](result.stdout)",1)

source=runner.read_text()
anchor='\\n    script=instrument_frame_hold(script)'
assert source.count(anchor)==1
source=source.replace(anchor,anchor+'\\n    script=instrument_viewport(script)',1)
anchor="'run_path':run_path"
assert source.count(anchor)==1
source=source.replace(anchor,anchor+",'instrument_viewport':instrument_viewport",1)
exec(compile(source,str(runner),'exec'),{'__file__':str(runner),'instrument_viewport':instrument_viewport})
