"""Writes the per-format leaves of one graph artifact over its exchange adapter and mounts them in the adapter file. Usage: leaves.py <adapter 🦀️.rs> <name> <Document type> <Error type>"""
import pathlib,sys
adapter=pathlib.Path(sys.argv[1]); name,document,error=sys.argv[2:5]
io=adapter.parent.parent
FORMATS=[("xml","📰️xml","1.0","GraphMl","GraphML"),("csv","📊️csv","rfc4180","NodesCsv","the node table as csv"),("xlsx","📕️xlsx","ecma-376","Xlsx","node and edge sheets"),("svg","🎨️svg","1.1","Svg","a drawing"),("pdf","📖️pdf","1.7","Pdf","a drawing"),("png","📷️png","1.2","Png","an image")]
mounts=[]
def leaf(relative,module,text):
    path=io/relative; path.parent.mkdir(parents=True,exist_ok=True); path.write_text(text,encoding="utf-8")
    mounts.append(f'#[path = "../{relative}"]\npub mod {module};\n')
for short,folder,version,variant,what in FORMATS:
    body=f"""//! 📤️ {name} → {short}: {what} of the whole document, through the shared graph exchange.

use super::{{to_exchange, {document}}};
use semio_s_artifact_stdio_exchange_graph::{{export, Exported, GraphError, GraphFormat}};

pub fn serialize_bytes(document: &{document}) -> Result<Exported, GraphError> {{
    export(&to_exchange(document), GraphFormat::{variant})
}}
"""
    if short=="csv":
        body+=f"""
pub fn serialize_edge_bytes(document: &{document}) -> Result<Exported, GraphError> {{
    export(&to_exchange(document), GraphFormat::EdgesCsv)
}}
"""
    leaf(f"📤️export/🧵️serializers/🗿️artifacts/{folder}/🔖️{version}/✳️any/🦀️.rs",f"{short}_export",body)
leaf("📥️import/🧩️deserializers/🗿️artifacts/📰️xml/🔖️1.0/✳️any/🦀️.rs","xml_import",f"""//! 📥️ {name} ← xml: a GraphML document through the shared graph exchange.

use super::{{from_exchange, {document}, {error}}};
use semio_s_artifact_stdio_exchange_graph::{{import, GraphFormat, Notice}};

pub fn deserialize_bytes(bytes: &[u8]) -> Result<({document}, Vec<Notice>), {error}> {{
    let imported = import(bytes, GraphFormat::GraphMl).map_err(|error| {error}(error.message))?;
    let (document, notices) = from_exchange(&imported.exchange)?;
    Ok((document, imported.notices.into_iter().chain(notices).collect()))
}}
""")
text=adapter.read_text(encoding="utf-8")
if "pub mod xml_import;" not in text:
    marker="#[cfg(test)]"
    assert marker in text
    text=text.replace(marker,"//#region 🍃️Leaves\n"+"".join(mounts)+"//#endregion 🍃️Leaves\n\n"+marker,1)
    adapter.write_text(text,encoding="utf-8")
print(len(mounts),"leaves")
