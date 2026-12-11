"""🧭 Trace the unverified optional TGA extension and regenerate Rust."""
import json,importlib.util
from pathlib import Path
root=Path.cwd();p=root/'✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any/🧭️spec-trace/🔣️.json';d=json.loads(p.read_text());ident='VD-18-TGA'
if ident not in d['specIds']:
 d['specIds'].append(ident);next(x for x in d['sections'] if x['id']=='building-services')['specIds'].append(ident)
 d['items'].append({'id':ident,'clause':'VDI 3805 Blatt 18:2013-09 §5.2.4, correction 18-0009','entity':'NativeRecord','realisation':{'kind':'check','checks':['vdi3805.18.tgaExtensionBasis.']},'description':{'en':'Reports the unverified optional TGA-number extension for pipe, register and wall-mat records.','de':'Meldet die ungeprüfte optionale TGA-Nummer-Erweiterung für Rohr-, Register- und Wandmattensätze.'}})
 p.write_text(json.dumps(d,ensure_ascii=False,indent=1)+'\n')
g=root/'✏️s/🔌️plugins/📕️norm/⚖️compliance/🧭️spec-trace/🧰️codegen/🐍️.py';s=importlib.util.spec_from_file_location('tracegen',g);m=importlib.util.module_from_spec(s);s.loader.exec_module(m);(p.parent/'🦀️.rs').write_text(m.render_rust(d));assert [x['id'] for x in d['items']]==d['specIds'];print('VDI optional TGA trace generated')
