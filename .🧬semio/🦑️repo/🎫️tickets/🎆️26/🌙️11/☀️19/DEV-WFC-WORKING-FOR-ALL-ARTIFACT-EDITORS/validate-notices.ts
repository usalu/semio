import {readFileSync} from "node:fs";
import {validateFaultNotices} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🛂️manifest/🟦️.ts";
const A="/Users/ueli/Documents/semio/✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/",E="/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
for(const f of["◻️2d"+E+"🧭️dispatch-and-artifact-editor/🦀️.rs","🧊️3d"+E+"🔗️graph-view-and-editor/🦀️.rs","🧱️grid3d"+E+"🦀️.rs","🔲️grid2d"+E+"🦀️.rs","🖼️bitmap"+E+"📝️artifact-editor/🦀️.rs"]){
 const s=readFileSync(A+f,"utf8"),n=Number(/\[\(&str, LocalizedLabel\); (\d+)\]/.exec(s)![1]);
 const rows=[...s.matchAll(/^\s*\((?:"([^"]+)"|fill_tool::TOOL_TOO_LARGE_FAULT), LocalizedLabel::native\("([^"]*)", "([^"]*)"\)\),/gm)].map(m=>({code:m[1]??"wfc.grid2d.solve.too-large",label:{native:{en:m[2],de:m[3]},reuse:{en:m[2],de:m[3]}}}));
 let r:unknown;try{r=validateFaultNotices(rows as never);}catch(e){r=String(e);}
 console.log(f.slice(0,12),"declared",n,"rows",rows.length,JSON.stringify(r)?.slice(0,300));
}
