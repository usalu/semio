"""🧪 Check each XLSX OPC derive against its descriptor-owned physical authority."""
from pathlib import Path
import json,re
root=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧬️mutations")
facade=root/"🦀️.rs"
rows=[("set_relationship","📎set-relationship","SetRelationship"),("remove_relationship","🧷remove-relationship","RemoveRelationship"),("set_content_type","📇set-content-type","SetContentType"),("remove_content_type","🧺remove-content-type","RemoveContentType")]
rows.extend([("insert_cell","➕️insert-cell","InsertCell"),("set_cell","✍️set-cell","SetCell"),("remove_cell","🧽️remove-cell","RemoveCell"),("restore_shared_formula","🔁️restore-shared-formula","RestoreSharedFormula")])
body=facade.read_text()
assert 'mod opc_mutations;' not in body
for module,owner,record in rows:
    path=root/owner/'🦀️.rs'
    assert path.is_file(),path
    source=path.read_text();descriptor=json.loads((path.parent/'🔣️.json').read_text())
    assert descriptor['owner']==path.parent.as_posix()
    assert descriptor['aggregateVariant']==record
    assert descriptor['semanticKind']==owner.lstrip(owner[0]+"\ufe0f")
    assert (path.parent/descriptor['payloadSchema']).is_file()
    assert source.count('dsl::MutationLeaf')==1
    assert re.search(r'pub struct\s+'+record+r'\b',source)
    assert '#[mutation_leaf(contract = ::protocol)]' in source
    assert f'#[path = "{owner}/🦀️.rs"]\npub mod {module};' in body
print("Eight restored XLSX derives each have their exact descriptor owner, schema, and public mount")
