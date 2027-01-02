import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {join,resolve,dirname} from "node:path";
import {pathToFileURL} from "node:url";
import Ajv from "ajv";
const gen=join(import.meta.dirname,"🗑️generated","bim-view-revision-stage");
const review=JSON.parse(readFileSync(join(gen,"review.json"),"utf8"));
const object=(suffix:string)=>{const row=review.changes.find((row:{path:string})=>row.path.endsWith(suffix));if(!row)throw Error(suffix);const bytes=readFileSync(join(gen,row.after));expect(Bun.SHA256.hash(bytes,"hex")).toBe(row.after);return bytes.toString()};
const modulePath=resolve("🧰️framework/🔨️modules/🌐️browser-bundle/🪟️view-context/🟦️.ts");
const text=object("browser-bundle/🪟️view-context/🟦️.ts").replace("../../🛂️manifest/👁️view-state-and-public-invocation/🟦️.ts",pathToFileURL(resolve(dirname(modulePath),"../../🛂️manifest/👁️view-state-and-public-invocation/🟦️.ts")).href);
const js=new Bun.Transpiler({loader:"ts"}).transformSync(text);
const parser=await import("data:text/javascript;base64,"+Buffer.from(js).toString("base64"));
const schema=JSON.parse(object("view-context/🧬️schema/🔣️.json"));
const fixture=JSON.parse(object("host-opening-context/🔣️.json"));
const view=await import(pathToFileURL(resolve("🧰️framework/🔨️modules/🛂️manifest/🧪️tests/🧫️fixtures/🟦️.ts")).href);
const validate=new Ajv({strict:true,allErrors:true}).addSchema(view.manifestViewContextSchema).compile(schema);
const max=18446744073709551615n;
const candidates:unknown[]=["0","1","9","10","18446744073709551614","18446744073709551615","18446744073709551616","184467440737095516150","01","+1","-1"," 1","1.0","1e1","",1,null,undefined,...Array.from({length:20},(_,i)=>(10n**BigInt(i)).toString())];
for(let i=0;i<200;i++){const n=(BigInt(i)*123456789012345679n)%25000000000000000000n;candidates.push(n.toString());}
const oracle=(x:unknown)=>typeof x==="string"&&/^[1-9][0-9]*$/u.test(x)&&BigInt(x)<=max;
test("schema and parser agree with bigint on canonical positive u64 and reject malformed payloads",()=>{
 for(const value of candidates){const row={...fixture.valid,viewRevision:value};const expected=oracle(value);expect(Boolean(validate(row)),String(value)).toBe(expected);if(expected){expect(parser.parseBrowserActorViewRevisionV1(value)).toBe(value);expect(parser.parseBrowserActorViewStateRequest(row).viewRevision).toBe(value)}else{expect(()=>parser.parseBrowserActorViewRevisionV1(value)).toThrow();expect(()=>parser.parseBrowserActorViewStateRequest(row)).toThrow()}}
 for(const row of fixture.invalid){const value=structuredClone(fixture.valid);if(row.remove)for(const key of row.remove)delete value[key];if(row.set)Object.assign(value,row.set);expect(Boolean(validate(value)),row.name).toBe(false);expect(()=>parser.parseBrowserActorViewStateRequest(value)).toThrow()}
});
