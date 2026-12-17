const root="✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
const replacements=[
["📋️clipboard/🧵️job/📋️metadata/🦀️.rs","use super::*;","use super::{MAX_ID_BYTES,MAX_NODES};\nuse semio_framework_value::{RetireOwned,ValueError,ValueRefusalKind};\nuse semio_framework_value::retirement::RetireOwned as RetireAuthority;\nuse semio_framework_value_native_owned::native_decoding::NativeDecodeControl;\nuse std::mem::size_of;\nfn fault(error:impl std::fmt::Display)->semio_framework::Fault{semio_framework::Fault::from(error.to_string())}\nfn refused()->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,\"Invalid drawing clipboard input / Ungültige Zeichnungsdaten in der Zwischenablage\")}"],
["📋️clipboard/🦀️.rs",'#[path="🛫️encode/🦀️.rs"]','#[path="🧵️job/📋️metadata/🦀️.rs"]\npub mod metadata;\n#[path="🛫️encode/🦀️.rs"]'],
["📋️clipboard/🧵️job/🦀️.rs",'#[path="📋️metadata/🦀️.rs"]\npub mod metadata;','use semio_s_artifact_draw_drawing_editor_interaction::clipboard::metadata;'],
["📋️clipboard/🧵️job/📋️metadata/🧪️tests/🔬️unit/🦀️.rs","use semio_s_artifact_draw_drawing_editor::clipboard_job::metadata::Table;","use semio_s_artifact_draw_drawing_editor_interaction::clipboard::metadata::Table;"]
];
const staged=[];
for(const[p,a,b]of replacements){const path=root+p,text=await Bun.file(path).text();if(text.split(a).length!==2)throw Error("Exact source anchor required: "+path);staged.push([path,text.replace(a,b)])}
for(const[path,text]of staged)await Bun.write(path,text);
console.log("Applied four guarded source edits");
