import {readFile} from "node:fs/promises";
export const row=JSON.parse(await readFile(import.meta.dir+"/cnc-router-peck-bore.json","utf8"));
export const settings={...row.drill,...row.machine},tool=Object.keys(settings);
export const arrays={hoodSize:3,hoodOffset:3,datum:3,bedMin:3,bedMax:3,cupOne:2,cupTwo:2,cupThree:2};
export const signed=new Set(["hoodOffset","datum","bedMin","bedMax","cupOne","cupTwo","cupThree"]),booleans=new Set(["vacuumConfirmed","extractionConfirmed"]);
export const authored=["datum","bedMin","bedMax","cupOne","cupTwo","cupThree",...booleans],fields=[...tool,...authored];
export const snake=s=>s.replace(/[A-Z]/g,c=>"_"+c.toLowerCase()),paramUnit=k=>k==="pointAngle"?"Angle":"Length",term=(k,i)=>k+(arrays[k]===2?["X","Y"][i]:["X","Y","Z"][i]);
export const measure={measure:"cncRouterPeckBore",...settings,datum:row.datum,bedMin:row.support.bed[0],bedMax:row.support.bed[1],cupOne:row.support.cups[0],cupTwo:row.support.cups[1],cupThree:row.support.cups[2],vacuumConfirmed:row.support.vacuumConfirmed,extractionConfirmed:row.support.extractionConfirmed};
export const recipe={recipe:"cncRouterPeckBore",...Object.fromEntries(tool.map(k=>[k,arrays[k]?Array.from({length:arrays[k]},(_,i)=>term(k,i)):k]))};
