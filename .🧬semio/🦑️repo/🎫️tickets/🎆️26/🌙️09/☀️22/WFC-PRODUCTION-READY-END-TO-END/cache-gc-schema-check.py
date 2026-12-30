from pathlib import Path
import json,sqlite3
p=Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🪦️source-cut-products/🧬️schema/🔣️.json")
s=p.read_text(); db=sqlite3.connect(":memory:")
op,required,areas=db.execute("select json_extract(?, '$.properties.policy.properties.collectingOperation.const'), exists(select 1 from json_each(?, '$.properties.policy.required') where value='collectingOperation'), json_extract(?, '$.properties.policy.properties.collectingAreas.const')",(s,s,s)).fetchone()
assert op=='gc' and required==1 and json.loads(areas)==['products','source-snapshots'],(op,required,areas)
print('source-cut collector schema declares the authored gc operation and both guarded areas')
