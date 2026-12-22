"""Compile the real dynamic metadata planner against projection-only XML/OPC types."""
from pathlib import Path
import sys
root=Path(__file__).resolve().parents[7]
source=root/"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧬️mutations/🧭️canonical-edit/dynamic-array-metadata.rs"
out=Path(sys.argv[1]);out.mkdir(parents=True,exist_ok=True)
s=source.read_text().replace('//! 🧬️ Bounded receipt for reversible dynamic-array metadata additions.','')
s=s.replace('#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree)]','#[derive(Clone, Debug, PartialEq)]').replace('#[canonical_json(owner = semio_framework_pack_json)]','').replace('#[value(rename_all = "camelCase")]','')
(out/'planner.rs').write_text(s)
