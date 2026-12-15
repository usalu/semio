import {readdirSync,readFileSync} from "node:fs";
import {join} from "node:path";
import {homedir} from "node:os";
import {isHostCapacityV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
const directory=process.env.SEMIO_HOST_CAPACITY_DIRECTORY??join(homedir(),"Library","Caches","semio","host-capacity");
const grants=join(directory,"grants"),bad:string[]=[];
const read=(path:string):unknown=>{try{return JSON.parse(readFileSync(path,"utf8"));}catch{return undefined;}};
for(const name of readdirSync(grants).filter(entry=>entry.endsWith(".json")&&!entry.includes(".wait")).sort()){
 const id=name.slice(0,-5),row=read(join(grants,name)),format=(read(join(grants,`${id}.format`)) as {format?:number}|undefined)?.format;
 const verdict=format!==9?`format ${format}`:!isHostCapacityV1("Grant",row)?"not a format-9 Grant":undefined;
 if(verdict!==undefined)bad.push(`${id}\t${verdict}`);
}
console.log(bad.length===0?"all rows are format-9 grants":bad.join("\n"));
