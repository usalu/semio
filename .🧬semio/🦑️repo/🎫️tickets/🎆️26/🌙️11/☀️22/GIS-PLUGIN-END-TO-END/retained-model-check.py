import hashlib, json, runpy
from pathlib import Path

ticket=Path(__file__).parent
probe=runpy.run_path(str(ticket/'gis-isolated-probe.py'))
base=Path('.cache/b/p/m/browser/prototype/component-models')
sources=['🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned/🧩️record/🔎️schema/🦀️.rs','🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔌️app/🦀️.rs']
for name,key in [('gis','42850d9a810eed73297710c9'),('stdio','ff2dca26f35d2cadeb93c740')]:
    root=base/key
    model=root/json.loads((root/'head.json').read_text())['generation']
    proof=probe['verify_model'](model,[],name)
    rows=dict(json.loads((model/'🧾️sources.json').read_text())['rows'])
    proof['sources']={source:hashlib.sha256(Path(source).read_bytes()).hexdigest()==rows.get(source) for source in sources}
    proof['descriptorBytes']=(model/'🛂️.descriptor.semio').stat().st_size
    print(json.dumps(proof,ensure_ascii=False))
