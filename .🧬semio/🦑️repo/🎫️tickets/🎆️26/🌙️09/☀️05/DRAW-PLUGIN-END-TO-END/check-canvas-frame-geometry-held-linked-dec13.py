"""🧪 Run nested mounted frame retirement under a transferred original Source hold."""
from pathlib import Path
from runpy import run_path

ticket=Path(__file__).resolve().parent
runner=ticket/'check-canvas-frame-grouped-linked-dec13.py'

def instrument_frame_hold(source):
    anchor="(ticket/'check-canvas-frame-grouped-fixture-dec13.rs').read_text()"
    assert source.count(anchor)==1
    source=source.replace(anchor,"run_path(str(ticket/\'check-canvas-frame-grouped-held-transform-dec13.py\'))[\'retirement_fixture\'](ticket)",1)
    source=source.replace('\nbody+=tests', '\nbody,tests=run_path(str(ticket/\'canvas-frame-geometry-fixture-dec13.py\'))[\'geometry_fixture\'](body,tests)\nbody+=tests',1)
    marker='\nbody+=tests'
    assert source.count(marker)==1
    return source.replace(marker,"\ntests=run_path(str(ticket/'check-canvas-frame-grouped-funding-dec13.py'))['fund_fixture'](tests)"+marker,1)

def make_frame_held_fixture(ticket):
    original=(ticket/'check-canvas-frame-grouped-fixture-dec13.rs').read_text()
    start=original.index('fn fixture_retire_painter(')
    stop=original.index('fn fixture_retire_handoff_port(',start)
    return original[:start]+(ticket/'check-canvas-frame-grouped-held-fixture-dec13.rs').read_text()+original[stop:]

script=runner.read_text()
anchor='def replace_job_facade(script,facade):'
assert script.count(anchor)==1
script=script.replace(anchor,anchor+'\n    script=instrument_frame_hold(script)',1)
exec(compile(script,str(runner),'exec'),{'__file__':str(runner),'instrument_frame_hold':instrument_frame_hold,'make_frame_held_fixture':make_frame_held_fixture,'run_path':run_path})
