from pathlib import Path
import re
root=Path('✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805')
base=root/'🏅️standards/🔖️1/🪆️subsets/✳️any'
reg=base/'🧬️schema/📸️snapshot/🗂️sheet-registry/🦀️.rs'
s=reg.read_text().replace('pub part1_edition: EditionId,','pub part1_edition: Option<EditionId>,').replace('pub current_edition: EditionId,','pub current_edition: Option<EditionId>,')
s=re.sub(r'(part1_edition|current_edition): EditionId::new\((\d+), (\d+)\)',r'\1: Some(EditionId::new(\2, \3))',s)
entries={28:('Elektrisch und gasbefeuerte Strahlungsheizungen','Electric and gas-fired radiant heaters','Published','Heating, Electrical',2022,2,None),33:('Regelungseinrichtungen und Zubehör','Controls and accessories','Checked','BuildingAutomation',2018,9,None),34:('Heizkessel für Holz und holzartige Brennstoffe','Boilers for wood and wood-like fuels','Project','Heating',None,None,None),35:('Klappen, Blenden und Volumenstromregler','Dampers, blinds and volume-flow controls','Checked','Ventilation',2008,1,(2001,11)),36:('Elektro-Durchlauferhitzer','Electric instantaneous water heaters','Draft','Sanitary, Electrical',2026,1,None),37:('Dezentrale Fassadenlüftungsgeräte','Decentralized façade ventilation units','Checked','Ventilation',2011,11,None),40:('Abscheideranlagen für die Entwässerung','Drainage separator systems','Published','Sanitary',2022,12,None),41:('Fernwärmestationen','District heating stations','Project','Heating',None,None,None),42:('Abscheide- und Entgasungseinrichtungen','Separation and degassing equipment','Project','Heating',None,None,None),43:('Druckhalteeinrichtungen','Pressure-maintaining devices','Checked','Heating',2019,4,(2011,10))}
for n,(de,en,status,domains,y,m,p1) in entries.items():
  dom=', '.join('Domain::'+v.strip() for v in domains.split(','))
  part='Some(EditionId::new(%d, %d))'%p1 if p1 else 'None'
  edition=f'Some(EditionId::new({y}, {m}))' if y else 'None'
  line=f'    SheetEntry {{ id: SheetId({n}), title_de: "{de}", title_en: "{en}", status: SchemaStatus::{status}, domains: &[{dom}], part1_edition: {part}, current_edition: {edition} }},'
  s,count=re.subn(r'    SheetEntry \{\s*id: SheetId\('+str(n)+r'\),.*?\},',lambda _:line,s,count=1,flags=re.S)
  assert count==1
s=s.replace('id: SheetId(38), title_de:', 'id: SheetId(38), title_de:')
s=re.sub(r'(id: SheetId\(38\).*?part1_edition:) Some\(EditionId::new\(2022, 7\)\)',r'\1 None',s)
reg.write_text(s)
proj=base/'🖐️handcrafted/🧮️projection/🦀️.rs'
s=proj.read_text().replace('format!("{}-{:02}", entry.current_edition.year, entry.current_edition.month)','entry.current_edition.map(|edition| format!("{}-{:02}", edition.year, edition.month)).unwrap_or_default()')
proj.write_text(s)
for path in [root/'🧪️tests/🔬️unit/🦀️.rs',base/'🧬️schema/💡️inferences/🧪️tests/🔬️published-record-corrections/🦀️.rs']:
 s=path.read_text()
 s=re.sub(r'(\.current_edition|\.part1_edition), EditionId::new\((.*?)\)\)',r'\1, Some(EditionId::new(\2)))',s)
 path.write_text(s)
checks=base/'🧬️schema/💡️inferences/🧱️sheet-checks/🦀️.rs'
s=checks.read_text().replace('7 | 9 | 10 | 16 | 19 | 21 | 38 =>','7 | 9 | 10 | 16 | 19 | 21 | 28 | 33..=43 =>')
checks.write_text(s)
evidence=base/'🧬️schema/💡️inferences/🧰️check-evidence/🦀️.rs'
s=evidence.read_text().replace('14 | 18 | 33 | 36 | 37 | 40 | 42','14 | 18').replace('11 | 28 | 34 | 35 | 41 | 43 | 44 | 45','11 | 44 | 45').replace('26 | 27 | 29 | 32 | 38 | 53','26 | 27 | 28 | 29 | 32..=43 | 53')
evidence.write_text(s)
fixture=base/'🧬️schema/💡️inferences/🧪️tests/🔬️unit/🧫️fixtures/published-sheet-scopes.tsv'
s=fixture.read_text()
for n in (28,33,35,37,40,43):
 de,en,status,domains,y,m,p1=entries[n]
 s+=f'{n}\t{y}\t{m}\t{de}\t{en}\n'
fixture.write_text(s)
