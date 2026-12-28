/** ⏱️ One run of the three checks of the live tree with an empty changeset: what each finds on the real checkout and how long it takes. */
import {join} from "node:path";
const [copy,live]=process.argv.slice(2) as [string,string];
const {landLiveGapsV1}=await import(join(copy,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🩺️live-gaps/🟦️.ts"));
const open=await landLiveGapsV1({root:live,changeset:{stage:{version:1,id:"measure",lane:"T1",title:"measure",bases:{},deletes:[]},entries:[],bytes:new Map()},environment:process.env,language:"en",notice:(line:string)=>console.log(line)});
console.log("lines that would end a landing: "+open.length);
process.exit(0);
