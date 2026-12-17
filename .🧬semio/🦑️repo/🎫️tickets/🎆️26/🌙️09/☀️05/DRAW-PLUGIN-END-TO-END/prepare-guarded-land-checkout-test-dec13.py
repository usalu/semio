"""🧩 Prepare temporary in-memory test inputs for the exact staged owners."""
from pathlib import Path
import contextlib, io, runpy, sys

ticket=Path(__file__).parent
land='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts'
def render(script,args):
    result=io.StringIO(); previous=sys.argv
    try:
        sys.argv=[str(ticket/script),*args]
        with contextlib.redirect_stdout(result): runpy.run_path(sys.argv[0],run_name='__main__')
    finally: sys.argv=previous
    return result.getvalue()
source=render('stage-land-generation-dec12.py',[land,'--source'])
schema=render('stage-land-generation-dec12.py',[land,'--schema'])
needle='import schema from "./🧬️schema/🔣️.json" with {type:"json"};'
assert source.count(needle)==1
source=source.replace(needle,'const schema = '+schema+';',1)
out=ticket/'🗑️generated'
(out/'gl.ts').write_text(source)
(out/'gd-land-schema.json').write_text(schema)
(out/'gcv.ts').write_text(render('stage-guarded-checkout-payload-verify-dec13.py',['--source']))
