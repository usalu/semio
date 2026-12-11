"""🧭 Add the performance-reference trace and regenerate the Rust twin."""
import json,importlib.util
from pathlib import Path
root=Path.cwd();p=root/'✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any/🧭️spec-trace/🔣️.json';d=json.loads(p.read_text());ident='VD-18-71021'
if ident not in d['specIds']:
 d['specIds'].append(ident);next(x for x in d['sections'] if x['id']=='building-services')['specIds'].append(ident)
 d['items'].append({'id':ident,'clause':'VDI 3805 Blatt 18:2013-09 §5.2.3, corrections 18-0010 and 18-0011','entity':'NativeRecord','realisation':{'kind':'check','checks':['vdi3805.18.record.710.21','vdi3805.18.performanceReferenceBasis.']},'description':{'en':'Corrected performance-data references at positions 22 and 23 and explicit unverified reference basis.','de':'Berichtigte Leistungsdatenverweise auf Positionen 22 und 23 sowie ausdrücklich ungeprüfte Verweisgrundlage.'}})
 p.write_text(json.dumps(d,ensure_ascii=False,indent=1)+'\n')
g=root/'✏️s/🔌️plugins/📕️norm/⚖️compliance/🧭️spec-trace/🧰️codegen/🐍️.py';s=importlib.util.spec_from_file_location('tracegen',g);m=importlib.util.module_from_spec(s);s.loader.exec_module(m);(p.parent/'🦀️.rs').write_text(m.render_rust(d));assert [x['id'] for x in d['items']]==d['specIds'];print('VDI performance-reference trace generated')
