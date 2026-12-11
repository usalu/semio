"""🧭 Trace panel capability and wall-mat corrections, then regenerate Rust."""
import json,importlib.util
from pathlib import Path
root=Path.cwd();p=root/'✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any/🧭️spec-trace/🔣️.json';d=json.loads(p.read_text());ident='VD-18-700'
if ident not in d['specIds']:
 d['specIds'].append(ident);next(x for x in d['sections'] if x['id']=='building-services')['specIds'].append(ident)
 d['items'].append({'id':ident,'clause':'VDI 3805 Blatt 18:2013-09 §5.2.3, correction 18-0006','entity':'NativeRecord','realisation':{'kind':'check','checks':['vdi3805.18.record.700']},'description':{'en':'Populated calculation, cooling and insulation/covering extension flags.','de':'Vorhandene Kennzeichen zu Berechnung, Kühlung und Erweiterbarkeit von Dämmung und Überdeckung.'}})
e=next(x for x in d['items'] if x['id']=='VD-18-71009');e['clause']='VDI 3805 Blatt 18:2013-09, corrections 18-0008 and 18-0013';e['description']={'en':'Checks the wall-mat index from August 2014 and populated blind-area and rotation fields from November 2016.','de':'Prüft den Wandmattenindex ab August 2014 und vorhandene Blindflächen- und Drehbarkeitsfelder ab November 2016.'}
p.write_text(json.dumps(d,ensure_ascii=False,indent=1)+'\n')
g=root/'✏️s/🔌️plugins/📕️norm/⚖️compliance/🧭️spec-trace/🧰️codegen/🐍️.py';s=importlib.util.spec_from_file_location('tracegen',g);m=importlib.util.module_from_spec(s);s.loader.exec_module(m);(p.parent/'🦀️.rs').write_text(m.render_rust(d));assert [x['id'] for x in d['items']]==d['specIds'];print('VDI panel capability trace generated')
