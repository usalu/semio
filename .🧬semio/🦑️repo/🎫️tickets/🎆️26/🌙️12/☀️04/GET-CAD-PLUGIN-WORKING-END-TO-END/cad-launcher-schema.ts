import {readFile} from "node:fs/promises";
import {dirname,join} from "node:path";

const capacitySchema="🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🗜️runtime/🔣️.json";

export async function activeLauncherWithCurrentSchema(pointer:string,root:string,excluded:ReadonlySet<string>):Promise<string|undefined>{
 try{
  const first=await readFile(pointer,"utf8"),generation=JSON.parse(first).generation;
  if(typeof generation!=="string"||!/^[a-f0-9]{64}$/u.test(generation)||excluded.has(generation))return;
  const schema=await readFile(join(root,capacitySchema));
  const binary=await readFile(join(dirname(pointer),"g",generation,"repo"));
  if(binary.indexOf(schema)<0)return;
  const [last,currentSchema]=await Promise.all([readFile(pointer,"utf8"),readFile(join(root,capacitySchema))]);
  return first===last&&schema.equals(currentSchema)?generation:undefined;
 }catch{return;}
}
