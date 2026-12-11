"""🧭 Trace Part 18 register and operating-mode corrections."""
import json,importlib.util
from pathlib import Path
root=Path.cwd();p=root/'✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any/🧭️spec-trace/🔣️.json';d=json.loads(p.read_text())
items=[{'id':'VD-18-71007','clause':'VDI 3805 Blatt 18:2013-09 §5.2.3, correction 18-0004','entity':'NativeRecord','realisation':{'kind':'check','checks':['vdi3805.18.record.710.07','vdi3805.18.retainedRegisterFactor.','vdi3805.18.registerReferenceBasis.']},'description':{'en':'Corrected register-element field positions, retained unused factor and unverified reference targets.','de':'Berichtigte Registerelement-Feldpositionen, beibehaltener nicht zu verwendender Faktor und ungeprüfte Verweisziele.'}},{'id':'VD-18-400','clause':'VDI 3805 Blatt 18:2013-09 §5.2.1, corrections 18-0014 and 18-0015','entity':'NativeRecord','realisation':{'kind':'check','checks':['vdi3805.18.record.400','vdi3805.18.electricPerformanceBasis.']},'description':{'en':'Hydraulic or electric operating-mode codes and unverified calculation data for applicable electric floor heating.','de':'Hydraulische oder elektrische Betriebsart und ungeprüfte Berechnungsdaten für anwendbare elektrische Fußbodenheizungen.'}}]
section=next(x for x in d['sections'] if x['id']=='building-services')
for item in items:
 if item['id'] not in d['specIds']:d['specIds'].append(item['id']);section['specIds'].append(item['id']);d['items'].append(item)
p.write_text(json.dumps(d,ensure_ascii=False,indent=1)+'\n')
g=root/'✏️s/🔌️plugins/📕️norm/⚖️compliance/🧭️spec-trace/🧰️codegen/🐍️.py';s=importlib.util.spec_from_file_location('tracegen',g);m=importlib.util.module_from_spec(s);s.loader.exec_module(m);(p.parent/'🦀️.rs').write_text(m.render_rust(d));assert [x['id'] for x in d['items']]==d['specIds'];print('VDI register and operating-mode trace generated')
