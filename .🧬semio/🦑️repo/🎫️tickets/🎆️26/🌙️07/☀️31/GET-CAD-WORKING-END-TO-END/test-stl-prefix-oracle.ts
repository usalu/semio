import { readFileSync } from "node:fs";
import Ajv from "ajv";
import { STLLoader } from "three/examples/jsm/loaders/STLLoader.js";
const root="🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/📦️mesh-io/🧪️tests/🔬️unit/",rows=JSON.parse(readFileSync(root+"🔣️stl-prefix.json","utf8")),schema=JSON.parse(readFileSync(root+"🔣️stl-prefix.schema.json","utf8"));
if(!new Ajv({strict:true}).validate(schema,rows))throw Error("Invalid neutral STL vectors");
for(const row of rows){
 const prefix=Uint8Array.from(row.prefixHex.match(/../g)?.map((x:string)=>parseInt(x,16))??[]);let data:Uint8Array;
 if(row.encoding==="binary"){data=new Uint8Array(134);data.set(prefix);const view=new DataView(data.buffer);view.setUint32(80,1,true);view.setFloat32(92,1,true);[0,0,0,2,0,0,0,3,0].forEach((value,i)=>view.setFloat32(96+i*4,value,true));}
 else{const body=(row.encoding==="ascii-upper"?"SOLID test\n":"solid test\n")+"facet normal 0 0 1\nouter loop\nvertex 0 0 0\nvertex 2 0 0\nvertex 0 3 0\nendloop\nendfacet\nendsolid test\n";const bytes=new TextEncoder().encode(body);data=new Uint8Array(prefix.length+bytes.length);data.set(prefix);data.set(bytes,prefix.length);}
 const oracleBytes=row.encoding==="binary"?data:new TextEncoder().encode(new TextDecoder().decode(data).trimStart().replace(/^SOLID/,"solid"));const position=new STLLoader().parse(oracleBytes.buffer).getAttribute("position"),got=Array.from(position.array);if(JSON.stringify(got)!==JSON.stringify([0,0,0,2,0,0,0,3,0]))throw Error(row.id+": "+JSON.stringify(got));
}
console.log("Ajv and Three STL geometry:",rows.length,"vectors passed");
