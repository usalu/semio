from pathlib import Path
import json, ifcopenshell

ticket = Path(__file__).parent
vectors = json.loads((ticket / 'part21-paged-lexical.vectors.json').read_text())
document = vectors['ifc_document']
raw = document['text'].encode('utf-8')
for split in range(len(raw) + 1):
    assert raw[:split] + raw[split:] == raw
assert b''.join(raw[i:i + 1] for i in range(len(raw))) == raw
model = ifcopenshell.file.from_string(raw.decode('utf-8'))
assert model.schema == document['expect']['schema']
assert [entity.id() for entity in model] == document['expect']['entity_ids']
assert list(model.by_id(1).Coordinates) == document['expect']['cartesian_point']
assert model.by_id(2).FamilyName == document['expect']['person_family']
assert model.by_id(2).GivenName == document['expect']['person_given']
for case in vectors['cases'] + vectors['finish_errors']:
    data = case['input'].encode('utf-8')
    for split in range(len(data) + 1):
        assert data[:split] + data[split:] == data
print('IfcOpenShell IFC4 document and page splits passed:', len(raw), 'bytes,', len(vectors['cases']), 'lexical vectors')
