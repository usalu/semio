import {readFileSync,existsSync} from "node:fs";import {createHash} from "node:crypto";
const base="🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/";
const pins=new Map([
 ["🦀️.rs","f499dbf5285615326151c685287c04b8ebe9c1492a9259dbf1199f8c923a0b18"],
 ["🪪️wire-entries/🦀️.rs","b47380d0a7ed823fecee5cef11593e69df073edfedfdcf4ebbde8fae18085f47"],
 ["📦️archive/🦀️.rs","6796f7b1a5877ac8a19d1322e8cd3bea2797aaa97f85737edaf619097c5c6251"],
 ["🎚️media-port-scope/🦀️.rs","4037c05ad76a407b1b6eefd277c4580aa1b9e35a4e4db2da464fc0ac1bade2b9"],
 ["🧪️tests/🪤️companion/🦀️.rs","813c685f4aa501119f1af7b6d79383ad8ccd34da245267fa8f85614aed750ad6"]
]);
function one(s:string,a:string,b:string){if(s.split(a).length!==2)throw Error("archive split anchor drift");return s.replace(a,b)}
export function buildArchiveSplit(){
 const m=new Map<string,{before:string|null,after:string}>();for(const [p,h]of pins){const path=base+p,before=readFileSync(path,"utf8");if(createHash("sha256").update(before).digest("hex")!==h)throw Error("preimage drift "+path);m.set(path,{before,after:before})}
 const entry=m.get(base+"🪪️wire-entries/🦀️.rs")!,marker="//#region 🔖️ChildPackEntry",i=entry.after.indexOf(marker);if(i<0)throw Error("record boundary missing");
 const archivePath=base+"📦️archive/📂️wire-records/🦀️.rs";if(existsSync(archivePath))throw Error("record target exists");
 m.set(archivePath,{before:null,after:"//! 🗃️ Document archive child and window envelope wire records.\n"+entry.after.slice(i)});entry.after=entry.after.slice(0,i);
 const archive=m.get(base+"📦️archive/🦀️.rs")!;archive.after+='\n#[path = "📂️wire-records/🦀️.rs"]\npub mod wire_records;\n';
 const root=m.get(base+"🦀️.rs")!;root.after=one(root.after,"pub use wire_entries::{AppDocumentIdentity, ChildHeadPackEntry, ChildPackEntry, MediaExportHandleWire, MediaExportStateWire, WindowConfigPackEntry};","pub use wire_entries::{AppDocumentIdentity, MediaExportHandleWire, MediaExportStateWire};\npub use semio_os_channel_archive::wire_records::{ChildHeadPackEntry, ChildPackEntry, WindowConfigPackEntry};");
 root.after=one(root.after,"        pub use crate::wire_entries::*;","        pub use crate::wire_entries::*;\n        pub use semio_os_channel_archive::wire_records::*;");
 const scope=m.get(base+"🎚️media-port-scope/🦀️.rs")!,testStart=scope.after.indexOf("#[cfg(test)]\nmod tests {");if(testStart<0)throw Error("scope law missing");
 const law=one(one(scope.after.slice(testStart),"#[cfg(test)]\nmod tests {\n    use super::*;","use semio_os_channel::{parse_media_export_port, qualify_media_export_port};"),"../🧪️tests/🧫️fixtures/🎚️media-port-scope/🔣️.json","../🧫️fixtures/🎚️media-port-scope/🔣️.json").replace(/\n}\s*$/,"\n");
 const testPath=base+"🧪️tests/🎚️media-port-scope/🦀️.rs";if(existsSync(testPath))throw Error("test target exists");m.set(testPath,{before:null,after:law});scope.after=scope.after.slice(0,testStart);
 m.get(base+"🧪️tests/🪤️companion/🦀️.rs")!.after+='\n#[path = "../🎚️media-port-scope/🦀️.rs"]\nmod media_port_scope_tests;\n';
 return m
}
if(import.meta.main)console.log(JSON.stringify({files:buildArchiveSplit().size}));
