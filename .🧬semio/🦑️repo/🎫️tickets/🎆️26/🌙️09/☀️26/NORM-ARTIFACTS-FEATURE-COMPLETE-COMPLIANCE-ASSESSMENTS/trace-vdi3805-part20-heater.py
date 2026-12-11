"""🧭 Add the storage heater correction trace and regenerate the Rust twin."""
import json,importlib.util
from pathlib import Path
root=Path.cwd();p=root/'✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any/🧭️spec-trace/🔣️.json';d=json.loads(p.read_text());ident='VD-20-71004'
if ident not in d['specIds']:
 d['specIds'].append(ident);next(x for x in d['sections'] if x['id']=='storage-records')['specIds'].append(ident)
 d['items'].append({'id':ident,'clause':'VDI 3805 Blatt 20:2017-02, correction 20-0005','entity':'NativeRecord','realisation':{'kind':'check','checks':['vdi3805.20.record.710.04','vdi3805.20.orientationBasis.']},'description':{'en':'Supplementary electric heater index, populated numeric and coded fields, and length applicability for vertical orientation.','de':'Index, vorhandene Zahlen- und Codefelder sowie Anwendbarkeit der Länge bei senkrechter Ausrichtung der elektrischen Zusatzwärmequelle.'}})
 p.write_text(json.dumps(d,ensure_ascii=False,indent=1)+'\n')
g=root/'✏️s/🔌️plugins/📕️norm/⚖️compliance/🧭️spec-trace/🧰️codegen/🐍️.py';s=importlib.util.spec_from_file_location('tracegen',g);m=importlib.util.module_from_spec(s);s.loader.exec_module(m);(p.parent/'🦀️.rs').write_text(m.render_rust(d));assert [x['id'] for x in d['items']]==d['specIds'];print('VDI heater trace generated')
