import { readFileSync } from "node:fs";
import Ajv from "ajv";
const f=JSON.parse(readFileSync("✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🎭️modes/👁️view/🪟️windows/🧊️3d/🧪️tests/🔬️unit/catalog-meshes.json","utf8"));
const valid=new Ajv().compile({type:"object",required:["catalog","parts","resolved"],properties:{parts:{type:"array",minItems:8},resolved:{type:"array",minItems:8},catalog:{type:"object"}}}); if(!valid(f)) throw Error("fixture schema");
const expected=[null,null,null,null,"secondary",null,null,null];
function projection(p,c){const d=p["3d"]??{}, id=d.representationId;if(d.meshUrl?.trim()||!id)return null;const k=c.parts.filter(k=>k.id===p.partKind);if(k.length!==1)return null;const r=k[0].representations.filter(r=>r.id===id);return r.length===1 && r[0].url?.trim()?id:null;}
f.parts.forEach((p,i)=>{if(projection(p,f.catalog)!==expected[i])throw Error(`case ${i}`)});
let c=structuredClone(f.catalog);c.parts[0].representations.push(structuredClone(c.parts[0].representations[2]));if(projection(f.parts[4],c)!==null)throw Error("duplicate representation");c=structuredClone(f.catalog);c.parts.push(structuredClone(c.parts[0]));if(projection(f.parts[4],c)!==null)throw Error("duplicate kind");
console.log("Ajv validates 8 projection vectors and 2 ambiguity cases");
