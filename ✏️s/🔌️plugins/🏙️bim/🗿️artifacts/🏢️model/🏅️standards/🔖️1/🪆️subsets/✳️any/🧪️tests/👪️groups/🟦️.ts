/** 👪️ Ajv checks the group mutation fixtures against the committed JSON schemas and the membership rules. */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {existsSync,readdirSync,readFileSync} from "node:fs";
import {join} from "node:path";
const tree=join(import.meta.dirname,"../..");
const read=(path:string)=>JSON.parse(readFileSync(path,"utf8"));
const documents=["🧬️schema/🔣️.json","🧬️schema/📸️snapshot/🔣️.json","🧬️schema/🔺️diff/🔣️.json"].map(path=>read(tree+"/"+path));
const ajv=new Ajv({strict:false,validateFormats:false});
for(const schema of documents)ajv.addSchema(schema);
const fixtures=tree+"/🧪️tests/🧫️fixtures/🧬️mutations";
test("group fixtures obey the schemas and the membership rules",()=>{
 let count=0;
 for(const leaf of readdirSync(fixtures))for(const name of readdirSync(fixtures+"/"+leaf)){
  if(!leaf.startsWith("👪️")&&!name.startsWith("👪️"))continue;
  const at=fixtures+"/"+leaf+"/"+name;
  const mutation=read(at+"/🦠️mutation/🔣️.json");
  if(leaf.endsWith("-group")&&leaf.startsWith("👪️")){
   const schema=tree+"/🧬️schema/🧬️mutations/"+leaf+"/🧬️schema/🔣️.json";expect(existsSync(schema)).toBe(true);
   const leafSchema=read(schema),validate=ajv.getSchema(leafSchema.$id)??ajv.compile(leafSchema);expect(validate(mutation),name+JSON.stringify(validate.errors)).toBe(true);
  }
  for(const side of["⬅️before","➡️after"]){
   const snapshot=read(at+"/📸️snapshot/"+side+"/🔣️.json");const validate=ajv.getSchema(documents[1].$id)!;expect(validate(snapshot),name+JSON.stringify(validate.errors)).toBe(true);
   const members=Object.values(snapshot.groups??{}).flatMap((group:any)=>group.members);expect(new Set(members).size).toBe(members.length);
   for(const group of Object.values(snapshot.groups??{})as any[]){expect(group.members.length).toBeGreaterThan(0);expect([...group.members].sort()).toEqual(group.members)}
  }
  const diff=ajv.getSchema(documents[2].$id)!;expect(diff(read(at+"/🔺️diff/🔣️.json")),name+JSON.stringify(diff.errors)).toBe(true);
  count++;
 }
 expect(count).toBe(13);
});
