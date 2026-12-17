import {readFile} from "node:fs/promises";
import {join,relative,resolve} from "node:path";
import {cargoPhysicalObservationsHoldV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/👁️witness/🟦️.ts";

const [origin,cut,input]=process.argv.slice(2);
if(!origin||!cut||!input)throw Error("Expected origin, cut and observation JSON");
const value=JSON.parse(await readFile(resolve(input),"utf8"));
const rows=Array.isArray(value)?value:value.observations;
if(!Array.isArray(rows)||!rows.length)throw Error("Expected nonempty observations");
const projected=rows.map((row:any)=>({...row,path:join(resolve(cut),relative(resolve(origin),row.path)),stat:undefined}));
if(cargoPhysicalObservationsHoldV1(resolve(cut),projected)){console.log("all observations hold");process.exit(0);}
let low=1,high=projected.length;while(low<high){const middle=Math.floor((low+high)/2);if(cargoPhysicalObservationsHoldV1(resolve(cut),projected.slice(0,middle)))low=middle+1;else high=middle;}
console.log(JSON.stringify({index:low-1,observation:rows[low-1],projected:projected[low-1]}));
