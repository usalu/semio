import {createHash} from "node:crypto";
const p="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/",editor=p+"✏️editor/";
const files=[editor+"tests.rs",editor+"🧪️behavior.rs",editor+"🧪️support.rs",p+"📦️packages/🦀️rust/Cargo.toml"];
const rows=await Promise.all(files.map(async path=>{const bytes=await Bun.file(path).bytes();return {path,hash:createHash("sha256").update(bytes).digest("hex"),text:new TextDecoder("utf-8",{fatal:true}).decode(bytes)};}));
const tests=rows[0]!.text, names=["loaned","reference_operation_wire","retained_contiguous_owner_loan","retained_edit_control_case","blank_details_retained_edits_preserve_wall_identity"];
const slices=names.map(name=>{const token="fn "+name+(name==="loaned"?"<T>(":"("),at=tests.indexOf(token),end=tests.indexOf("\n}\n",at);if(at<0||end<0||tests.indexOf(token,at+1)>=0)throw Error("split preimage: "+name);return {name,bytes:end+3-at,hash:createHash("sha256").update(tests.slice(at,end+3)).digest("hex")};});
if(!rows[1]!.text.includes('include!("🧪️support.rs");')||!rows[2]!.text.includes('mod tree_probe;')||!rows[3]!.text.includes('name = "editor-behavior"')||!tests.includes('include_str!("tests.json")'))throw Error("split preimage: owner anchors");
console.log(JSON.stringify({version:1,files:rows.map(({path,hash})=>({path,hash})),slices,focusRequiresStandaloneSupport:true}));
