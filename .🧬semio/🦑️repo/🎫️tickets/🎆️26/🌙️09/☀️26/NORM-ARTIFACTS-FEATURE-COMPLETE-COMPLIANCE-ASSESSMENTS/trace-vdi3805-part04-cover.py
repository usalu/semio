# coding: utf-8
"""🧭 Add the pump-cover trace and regenerate the Rust twin."""
import json,importlib.util
from pathlib import Path
root=Path.cwd()
p=root/'✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any/🧭️spec-trace/🔣️.json'
d=json.loads(p.read_text()); ident='VD-04-71041'
if ident not in d['specIds']:
    d['specIds'].append(ident)
    next(x for x in d['sections'] if x['id']=='water-and-sanitary')['specIds'].append(ident)
    d['items'].append({'id':ident,'clause':'VDI 3805 Blatt 4:2021-02, correction 04-0009','entity':'NativeRecord','realisation':{'kind':'check','checks':['vdi3805.4.record.710.41']},'description':{'en':'Pump cover record: index, reported loading classes, material, securing and tightness codes, mass format, and the conditional description for other material.','de':'Pumpenschacht-Abdeckung: Index, angegebene Belastungsklassen, Material-, Lagesicherungs- und Dichtheitskennziffern, Masseformat und bedingte Beschreibung bei sonstigem Material.'}})
    p.write_text(json.dumps(d,ensure_ascii=False,indent=1)+'\n')
g=root/'✏️s/🔌️plugins/📕️norm/⚖️compliance/🧭️spec-trace/🧰️codegen/🐍️.py'
s=importlib.util.spec_from_file_location('tracegen',g);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
(p.parent/'🦀️.rs').write_text(m.render_rust(d))
assert [x['id'] for x in d['items']]==d['specIds']
print('VDI trace generated with pump cover check')
