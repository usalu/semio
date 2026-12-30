import {expect, test} from "bun:test";
import Ajv from "ajv";
import {readdir, readFile} from "node:fs/promises";
import {join} from "node:path";
import vectors from "./mutation-union-vectors.json";

const directory=join(import.meta.dir,"../../../../../../../✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations");
const union=JSON.parse(await readFile(join(directory,"🔣️.json"),"utf8"));
const names=await readdir(directory,{withFileTypes:true});
const ids:string[]=[];
for(const name of names){
 if(!name.isDirectory())continue;
 const data=await readFile(join(directory,name.name,"🧬️schema","🔣️.json"),"utf8").catch(()=>undefined);
 if(data!==undefined){const schema=JSON.parse(data);if(typeof schema.$id==="string")ids.push(schema.$id);}
}
const validator=new Ajv({strict:false});
for(const id of ids)validator.addSchema({$id:id,type:"object",properties:{marker:{const:id}},required:["marker"]});
const validate=validator.compile(union);
for(const vector of vectors)test(vector.id,()=>{
 expect(validate({marker:vector.id})).toBe(vector.accepted);
});
