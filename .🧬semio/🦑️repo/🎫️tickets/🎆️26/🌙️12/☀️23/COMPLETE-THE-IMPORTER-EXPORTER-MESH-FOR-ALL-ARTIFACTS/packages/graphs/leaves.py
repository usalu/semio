"""Writes the per-format leaves of one graph artifact over its exchange adapter and mounts them in the adapter file. Usage: leaves.py <adapter 🦀️.rs> <name> <Document type> <Error type> [--text]. --text adds json and txt leaves; an Error type of GraphError means from_exchange returns a value with .document and .notices."""
import pathlib,sys
adapter=pathlib.Path(sys.argv[1]); name,document,error=sys.argv[2:5]
with_text="--text" in sys.argv[5:]; own=error!="GraphError"
io=adapter.parent.parent
FORMATS=[("xml","📰️xml","1.0","GraphMl","GraphML"),("csv","📊️csv","rfc4180","NodesCsv","the node table as csv"),("xlsx","📕️xlsx","ecma-376","Xlsx","node and edge sheets"),("svg","🎨️svg","1.1","Svg","a drawing"),("pdf","📖️pdf","1.7","Pdf","a drawing"),("png","📷️png","1.2","Png","an image")]
if with_text: FORMATS=[("json","🔣️json","rfc8259","Json","the exchange as json"),("txt","🔤️txt","utf-8","Txt","the exchange as text")]+FORMATS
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
imports=[("xml","📰️xml","1.0","GraphMl","a GraphML document")]
if with_text: imports+=[("json","🔣️json","rfc8259","Json","the exchange json"),("txt","🔤️txt","utf-8","Txt","the exchange text")]
for short,folder,version,variant,what in imports:
    result=f"Result<({document}, Vec<Notice>), {error}>"
    uses=f"from_exchange, {document}"+(f", {error}" if own else "")
    graph="import, GraphFormat, Notice"+("" if own else ", GraphError")
    if own:
        code=f"""    let imported = import(bytes, GraphFormat::{variant}).map_err(|error| {error}(error.message))?;
    let (document, notices) = from_exchange(&imported.exchange)?;
    Ok((document, imported.notices.into_iter().chain(notices).collect()))"""
    else:
        code=f"""    let imported = import(bytes, GraphFormat::{variant})?;
    let read = from_exchange(&imported.exchange)?;
    Ok((read.document, imported.notices.into_iter().chain(read.notices).collect()))"""
    leaf(f"📥️import/🧩️deserializers/🗿️artifacts/{folder}/🔖️{version}/✳️any/🦀️.rs",f"{short}_import",f"""//! 📥️ {name} ← {short}: {what} through the shared graph exchange.

use super::{{{uses}}};
use semio_s_artifact_stdio_exchange_graph::{{{graph}}};

pub fn deserialize_bytes(bytes: &[u8]) -> {result} {{
{code}
}}
""")
text=adapter.read_text(encoding="utf-8")
if "pub mod xml_import;" not in text:
    marker="#[cfg(test)]"
    assert marker in text
    text=text.replace(marker,"//#region 🍃️Leaves\n"+"".join(mounts)+"//#endregion 🍃️Leaves\n\n"+marker,1)
    adapter.write_text(text,encoding="utf-8")
print(len(mounts),"leaves")
