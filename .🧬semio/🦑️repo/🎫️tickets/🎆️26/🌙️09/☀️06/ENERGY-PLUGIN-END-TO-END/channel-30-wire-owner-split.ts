import { readFileSync, existsSync } from "node:fs";
import { createHash } from "node:crypto";
const base = "🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/";
const pins = new Map([
 [base+"🦀️.rs","f499dbf5285615326151c685287c04b8ebe9c1492a9259dbf1199f8c923a0b18"],
 [base+"🪪️wire-entries/🦀️.rs","b47380d0a7ed823fecee5cef11593e69df073edfedfdcf4ebbde8fae18085f47"],
 [base+"📦️packages/🦀️rust/Cargo.toml","d71ce0f726cdb149a9295d26dc2f9b1850d2c88f2108eee9ca9db8615275cf37"],
 [base+"🎚️media-port-scope/🦀️.rs","4037c05ad76a407b1b6eefd277c4580aa1b9e35a4e4db2da464fc0ac1bade2b9"],
 [base+"🧪️tests/🪤️companion/🦀️.rs","813c685f4aa501119f1af7b6d79383ad8ccd34da245267fa8f85614aed750ad6"],
 ["Cargo.toml","ddaf0494904e3c4b26bd5bf7e0cc4772a4954711c060ac3e7b0d5616d775a636"],
 ["Cargo.lock","b0f15795590f127b307547762b37baf9039e6244f3b35001e6b6fd0052f6abda"]
]);
function one(s:string,a:string,b:string){if(s.split(a).length!==2)throw Error("split anchor drift "+a);return s.replace(a,b)}
export function buildWireSplit(){
 const m=new Map<string,{before:string|null,after:string}>();for(const [p,h]of pins){const before=readFileSync(p,"utf8");if(createHash("sha256").update(before).digest("hex")!==h)throw Error("split preimage drift "+p);m.set(p,{before,after:before})}
 const p=base+"🪪️wire-entries/🦀️.rs", e=m.get(p)!, s=e.before!;
 const start=s.indexOf("/// 🪪️ A bounded"), begin=s.indexOf("//#region 🔖️MediaExportWire"), end=s.indexOf("//#endregion 🔖️MediaExportWire")+"//#endregion 🔖️MediaExportWire".length;
 if(start<0||begin<start||end<begin)throw Error("wire taxonomy anchors absent");
 const schemaPath=base+"🪪️wire-schema/🦀️.rs",manifestPath=base+"🪪️wire-schema/📦️packages/🦀️rust/Cargo.toml";
 if(existsSync(schemaPath)||existsSync(manifestPath))throw Error("split target already exists");
 const handleStart=s.indexOf("#[derive(Clone, Debug, Default, PartialEq, Eq)]",begin), enumStart=s.indexOf("#[derive(Clone, Copy, Debug, PartialEq, Eq)]",handleStart);if(handleStart<begin||enumStart<handleStart)throw Error("media handle anchors absent");
 const schemaSource="//! 🪪️ App channel document and window wire schema.\n"+s.slice(start,begin)+s.slice(handleStart,enumStart)+s.slice(end);
 const manifest=`[package]
workspace = "../../../../../../../../.."
name = "semio-os-channel-wire-schema"
version = "0.1.0"
edition = "2021"
rust-version.workspace = true
description = "App channel document and window wire records"

[package.metadata.semio]
role = "framework"
id = "os-channel-wire-schema"

[lints]
workspace = true

[lib]
path = "../../🦀️.rs"

[dependencies]
semio-framework-value = { path = "../../../../../../../../🔨️modules/🌱️value/📦️packages/🦀️rust" }
serde = { version = "1.0.219", features = ["derive"] }
`;
 m.set(schemaPath,{before:null,after:schemaSource});m.set(manifestPath,{before:null,after:manifest});
 e.after=s.slice(0,start)+s.slice(begin,handleStart)+s.slice(enumStart,end)+"\n";
 const root=m.get(base+"🦀️.rs")!;
 root.after=one(root.after,"pub use wire_entries::{AppDocumentIdentity, ChildHeadPackEntry, ChildPackEntry, MediaExportHandleWire, MediaExportStateWire, WindowConfigPackEntry};","pub use wire_entries::MediaExportStateWire;\npub use semio_os_channel_wire_schema::{AppDocumentIdentity, ChildHeadPackEntry, ChildPackEntry, MediaExportHandleWire, WindowConfigPackEntry};");
 root.after=one(root.after,"        pub use crate::wire_entries::*;","        pub use crate::wire_entries::*;\n        pub use semio_os_channel_wire_schema::*;");
 const toml=m.get(base+"📦️packages/🦀️rust/Cargo.toml")!;
 toml.after=one(toml.after,"[dependencies]","[dependencies]\nsemio-os-channel-wire-schema = { path = \"../../🪪️wire-schema/📦️packages/🦀️rust\" }");
 const workspace=m.get("Cargo.toml")!, anchor='    "'+base+'📸️projection/📦️packages/🦀️rust",';
 workspace.after=one(workspace.after,anchor,anchor+'\n    "'+base+'🪪️wire-schema/📦️packages/🦀️rust",');
 const lock=m.get("Cargo.lock")!;
 const packageStart=lock.after.indexOf('name = "semio-os-channel"\n'), packageEnd=lock.after.indexOf("\n]\n",packageStart);
 if(packageStart<0||packageEnd<0)throw Error("missing lock package");
 let packageText=lock.after.slice(packageStart,packageEnd);
 packageText=one(packageText,' "semio-os-channel-projection",',' "semio-os-channel-projection",\n "semio-os-channel-wire-schema",');
 lock.after=lock.after.slice(0,packageStart)+packageText+lock.after.slice(packageEnd);
 const insertion='[[package]]\nname = "semio-os-channel-wire-schema"\nversion = "0.1.0"\ndependencies = [\n "semio-framework-value",\n "serde",\n]\n\n';
 const next='[[package]]\nname = "semio-os-kernel"';lock.after=one(lock.after,next,insertion+next);
 const scope=m.get(base+"🎚️media-port-scope/🦀️.rs")!;
 const testStart=scope.after.indexOf("#[cfg(test)]\nmod tests {");
 if(testStart<0)throw Error("scope law anchor missing");
 const module=scope.after.slice(testStart);
 const law=one(one(module,"#[cfg(test)]\nmod tests {\n    use super::*;","use semio_os_channel::{parse_media_export_port, qualify_media_export_port};"),"../🧪️tests/🧫️fixtures/🎚️media-port-scope/🔣️.json","../🧫️fixtures/🎚️media-port-scope/🔣️.json").replace(/\n}\s*$/, "\n");
 const testPath=base+"🧪️tests/🎚️media-port-scope/🦀️.rs";if(existsSync(testPath))throw Error("scope law target exists");
 m.set(testPath,{before:null,after:law});scope.after=scope.after.slice(0,testStart);
 const companion=m.get(base+"🧪️tests/🪤️companion/🦀️.rs")!;
 companion.after+='\n#[path = "../🎚️media-port-scope/🦀️.rs"]\nmod media_port_scope_tests;\n';
 return m
}
if(import.meta.main)console.log(JSON.stringify({files:buildWireSplit().size}));
