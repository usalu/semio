"""🧭 Trace Part 20 installation and construction corrections."""
import json,importlib.util
from pathlib import Path
root=Path.cwd();p=root/'✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any/🧭️spec-trace/🔣️.json';d=json.loads(p.read_text())
items=[{'id':'VD-20-300','clause':'VDI 3805 Blatt 20:2017-02 §4.2.1, correction 20-0015','entity':'NativeRecord','realisation':{'kind':'check','checks':['vdi3805.20.record.300']},'description':{'en':'Storage installation codes including the January 2019 standing-or-hanging addition and manufacturer-specific range.','de':'Aufstellungskennziffern einschließlich der Ergänzung stehend oder hängend ab Januar 2019 und des herstellerspezifischen Bereichs.'}},{'id':'VD-20-400','clause':'VDI 3805 Blatt 20:2017-02 §4.2.1, correction 20-0016','entity':'NativeRecord','realisation':{'kind':'check','checks':['vdi3805.20.record.400']},'description':{'en':'Storage construction codes and manufacturer-specific range under the corrected table name.','de':'Speicherbauartkennziffern und herstellerspezifischer Bereich unter dem berichtigten Tabellennamen.'}}]
section=next(x for x in d['sections'] if x['id']=='storage-records')
for item in items:
 if item['id'] not in d['specIds']:d['specIds'].append(item['id']);section['specIds'].append(item['id']);d['items'].append(item)
p.write_text(json.dumps(d,ensure_ascii=False,indent=1)+'\n')
g=root/'✏️s/🔌️plugins/📕️norm/⚖️compliance/🧭️spec-trace/🧰️codegen/🐍️.py';s=importlib.util.spec_from_file_location('tracegen',g);m=importlib.util.module_from_spec(s);s.loader.exec_module(m);(p.parent/'🦀️.rs').write_text(m.render_rust(d));assert [x['id'] for x in d['items']]==d['specIds'];print('VDI storage-variant trace generated')
