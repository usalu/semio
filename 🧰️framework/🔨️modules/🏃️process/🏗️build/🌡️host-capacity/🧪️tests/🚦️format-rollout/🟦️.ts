/** 🚦 Contract: a writer never writes a grant format newer than the installed reader of this host reads (`hostGrantWriteFormatV1`): the reader format comes from the sealed manifest of the installed binary, an unusable manifest means the oldest supported format, and the source format is a ceiling. The vectors equal the independent Python oracle and the Rust twin; the manifest shape is checked by Ajv, an independent validator.
 * @see ./🐍️.py
 * @see ./🦀️.rs
 * @see ./🔣️.json
 * @see ../../📏️decision/🟦️.ts (`hostGrantWriteFormatV1`) */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {hostGrantWriteFormatV1} from "../../🟦️.ts";
import schema from "../../🧬️schema/🔣️.json";
import vectors from "./🔣️.json";

const python=testPythonV1()??Bun.which("python3")??"python3",oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url));
const expected=(()=>{const done=Bun.spawnSync([python,"-I",oracle]);if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as number[];})();

test("the write format is the installed reader's, capped by the source, exactly as the Python oracle says",()=>{
 vectors.cases.forEach((row,index)=>{
  expect(hostGrantWriteFormatV1(vectors.source,row.manifest),row.name).toBe(expected[index]!);
  expect(expected[index],row.name).toBe(row.write);
 });
});

test("the oldest supported format of the vectors is the one the schema declares",()=>{
 expect(schema.definitions.Protocol.const.oldestGrantFormat).toBe(vectors.oldest);
});

test("Ajv agrees which manifests carry a usable reader format",()=>{
 const check=new Ajv({strict:true}).compile({type:"object",required:["grantFormat"],properties:{grantFormat:{type:"integer",minimum:vectors.oldest}}});
 vectors.cases.forEach(row=>expect(check(row.manifest)&&hostGrantWriteFormatV1(vectors.source,row.manifest)===Math.min(vectors.source,(row.manifest as {grantFormat:number}).grantFormat),row.name).toBe(row.manifest!==null&&typeof row.manifest==="object"&&check(row.manifest)));
});
