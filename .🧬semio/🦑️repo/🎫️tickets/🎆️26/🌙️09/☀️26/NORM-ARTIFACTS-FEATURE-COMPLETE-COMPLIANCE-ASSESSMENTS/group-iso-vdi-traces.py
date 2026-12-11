import importlib.util
import json
from pathlib import Path

root = Path(__file__).resolve().parents[7]
norm = root / '✏️s/🔌️plugins/📕️norm'
generator = norm / '⚖️compliance/🧭️spec-trace/🧰️codegen/🐍️.py'
spec = importlib.util.spec_from_file_location('trace_codegen', generator)
codegen = importlib.util.module_from_spec(spec)
spec.loader.exec_module(codegen)

groups = {
    'iso16757': [
        ('catalogue', 'Catalogue and properties', 'Katalog und Eigenschaften', ['ISO-01', 'ISO-02', 'ISO-03']),
        ('geometry', 'Geometry and clearance', 'Geometrie und Freiraum', ['ISO-04', 'ISO-05', 'ISO-11']),
        ('dictionary', 'Dictionary and vocabulary', 'Wörterbuch und Vokabular', ['ISO-06', 'ISO-07']),
        ('exchange', 'Exchange and IFC projection', 'Austausch und IFC-Abbildung', ['ISO-08', 'ISO-09', 'ISO-10', 'ISO-12']),
    ],
    'vdi3805': [
        ('fundamentals', 'Fundamentals and file records', 'Grundlagen und Dateisätze', ['VD-01', 'VD-02']),
        ('building-services', 'Building services product sheets', 'Produktblätter der Gebäudetechnik', ['VD-03', 'VD-04', 'VD-05', 'VD-06', 'VD-07', 'VD-08', 'VD-09', 'VD-10', 'VD-11', 'VD-12', 'VD-16', 'VD-19', 'VD-20', 'VD-08-SCOPE', 'VD-22-SCOPE']),
        ('pipes', 'Pipes and fittings', 'Rohre und Formstücke', ['VD-29', 'VD-30', 'VD-29-71022', 'VD-29-700', 'VD-29-71001', 'VD-29-71002']),
        ('electrical', 'Electrical product sheets and drafts', 'Elektroproduktblätter und Entwürfe', ['VD-66', 'VD-67', 'VD-53-SCOPE', 'VD-60-SCOPE', 'VD-61-SCOPE', 'VD-62-SCOPE', 'VD-63-SCOPE', 'VD-64-SCOPE', 'VD-65-DRAFT']),
        ('systems', 'Systems and components', 'Systeme und Komponenten', ['VD-100', 'VD-101']),
        ('heat-pump-records', 'Heat pump record corrections', 'Korrekturen der Wärmepumpensätze', ['VD-22-71015', 'VD-22-71016', 'VD-22-71017', 'VD-22-110', 'VD-22-400', 'VD-22-700', 'VD-22-71009', 'VD-22-71010']),
        ('ventilation-records', 'Ventilation record corrections', 'Korrekturen der Lüftungsgerätesätze', ['VD-23-71003', 'VD-23-71017', 'VD-23-71011']),
    ],
}

for code, sections in groups.items():
    folder = Path(codegen.trace_dir(code))
    path = folder / '🔣️.json'
    doc = json.loads(path.read_text(encoding='utf-8'))
    doc['sections'] = [{'id': key, 'title': {'en': en, 'de': de}, 'specIds': ids} for key, en, de, ids in sections]
    ids = [item['id'] for item in doc['items']]
    assigned = [item for section in doc['sections'] for item in section['specIds']]
    assert len(assigned) == len(set(assigned)) and set(assigned) == set(ids)
    rust = codegen.render_rust(doc)
    path.write_text(json.dumps(doc, ensure_ascii=False, indent=1) + '\n', encoding='utf-8')
    (folder / '🦀️.rs').write_text(rust, encoding='utf-8')
    print(code, len(ids), len(sections))
