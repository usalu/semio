"""🧪 Run genuine grouped retirement under a transferred held Source allowance."""
from pathlib import Path

ticket=Path(__file__).resolve().parent
runner=ticket/'check-canvas-grouped-original-linked-dec13.py'

def instrument_held_grouped(source):
    anchor='(ticket/\'check-canvas-grouped-original-fixture-dec13.rs\').read_text()'
    assert source.count(anchor)==1
    source=source.replace(anchor,"run_path(str(ticket/'check-canvas-grouped-held-transform-dec13.py'))['retirement_fixture'](ticket)",1)
    marker='\nbody+=tests'
    assert source.count(marker)==1
    return source.replace(marker,"\ntests=run_path(str(ticket/'check-canvas-grouped-held-transform-dec13.py'))['fund_fixture'](tests)\nbody=run_path(str(ticket/'check-canvas-grouped-held-transform-dec13.py'))['diagnose_decode'](body)"+marker,1)

script=runner.read_text()
anchor='def replace_job_facade(script,facade):'
assert script.count(anchor)==1
script=script.replace(anchor,anchor+'\n    script=instrument_held_grouped(script)',1)
exec(compile(script,str(runner),"exec"),{"__file__":str(runner),"instrument_held_grouped":instrument_held_grouped})
