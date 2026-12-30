import {readFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {resolve} from "node:path";
import {strict as assert} from "node:assert";
const owner="🧰️framework/🔨️modules/🛂️manifest/🖼️view-model/🦀️.rs";
const base="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
const editor=base+"🖥️editor-impl/🦀️.rs", gesture=base+"🧵️gesture-reduce/🦀️.rs";
const count=(s:string,x:string)=>s.split(x).length-1;
function classify(model:string,e:string,g:string):string {
 const eNew=count(e,"view_state.window_utility(None)"),gNew=count(g,"view.window_utility(None)");
 const eOld=count(e,"view_state.active_utility_id.as_deref()"),gOld=count(g,"view.active_utility_id.as_deref()");
 const method=/pub\s+fn\s+window_utility\s*\(\s*&self\s*,\s*window_id\s*:\s*Option<&str>\s*\)\s*->\s*Option<&str>/u.test(model);
 if(eNew===0&&gNew===0&&eOld===2&&gOld===1)return "projected-field";
 if(eNew===2&&gNew===1&&eOld===0&&gOld===0&&method)return "window-utility";
 throw Error(JSON.stringify({eNew,gNew,eOld,gOld,method}));
}
const root=resolve(process.argv[2]??".");
const files=[owner,editor,gesture].map(path=>({path,text:readFileSync(resolve(root,path),"utf8")}));
const [model,e,g]=files.map(f=>f.text) as [string,string,string];
const state=classify(model,e,g);
if(state==="window-utility"){
 assert.throws(()=>classify(model.replace("pub fn window_utility(","pub fn missing_utility("),e,g));
 assert.throws(()=>classify(model,e.replace("view_state.window_utility(None)","view_state.active_utility_id.as_deref()"),g));
}
console.log(JSON.stringify({root,state,files:files.map(({path,text})=>({path,sha256:createHash("sha256").update(text).digest("hex")}))},null,2));
