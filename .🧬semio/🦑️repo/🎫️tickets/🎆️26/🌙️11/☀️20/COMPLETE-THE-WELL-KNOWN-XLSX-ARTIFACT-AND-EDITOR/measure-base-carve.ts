import { readFileSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
const root = process.cwd();
const { measureRustCrate, crateTreeWasmCfg } = await import(pathToFileURL(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️authoring/📦️crate-tree/🗺️plan/📏️measure/🟦️.ts")).href);
const base=join(root,"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base");
const editor=join(base,"✏️editor"), ref=join(editor,"🧮️reference-work");
const overlay=new Map<string,string>();
let facade=readFileSync(join(base,"📦️packages/🦀️rust/🦀️.rs"),"utf8");
let start=facade.indexOf("#[path = \".\"]\npub mod viewer {"); if(start<0) throw Error("viewer"); facade=facade.slice(0,start)+"pub use semio_s_artifact_stdio_xlsx_base_viewer as viewer;\n";
overlay.set(join(base,"📦️packages/🦀️rust/🦀️.rs"),facade);
let e=readFileSync(join(editor,"🦀️.rs"),"utf8");
const cmd=join(editor,"🧮️reference-work"); let c=readFileSync(join(cmd,"🦀️.rs"),"utf8");
for (const [file,name] of [["🧭️edit-rules/🦀️.rs","edit_rules"],["🎮️commands/workbook.rs","workbook_commands"],["📶️activity/🦀️.rs","activity"]]) {
 const old=`#[path = \"${file}\"]\npub mod ${name};`; if(!e.includes(old)) throw Error(old); e=e.replace(old,`pub use semio_s_artifact_stdio_xlsx_base_reference_work::${name};`); c+=`\n#[path = \"../${file}\"]\npub mod ${name};\n`;
}
overlay.set(join(editor,"🦀️.rs"),e); overlay.set(join(cmd,"🦀️.rs"),c);
for (const [name,entry] of [["base",join(base,"📦️packages/🦀️rust/🦀️.rs")],["reference-work",join(cmd,"🦀️.rs")]]) {const m=await measureRustCrate(root,entry,false,overlay,undefined,crateTreeWasmCfg());console.log(name,JSON.stringify({files:m.files,bytes:m.bytes,lines:m.lines}));}
