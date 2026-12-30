import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { createHash } from "node:crypto";
import { makeFixture } from "./ifc-earlier-private-label-fixture.ts";
const dir=join(import.meta.dirname,"🗑️generated","r160-browser");
await mkdir(dir,{recursive:true});
const compare=process.argv[2]==="--compare";
for (const [index,edition] of (["IFC4","IFC2X3"] as const).entries()){
 const value=index===0?"9007199254740993":"-9223372036854775808";
 const source=await makeFixture(edition);
 assert.equal(source.split("IFCLABEL('Reference A')").length,2);
 assert.equal(source.split("#9001));").length,2);
 assert.ok(!source.includes("#9020"));
 const end=source.lastIndexOf("ENDSEC;");
 const input=(source.slice(0,end)+"#9020=IFCPROPERTYSINGLEVALUE('Approved',$,IFCBOOLEAN(.F.),$);\n"+source.slice(end))
  .replace("IFCLABEL('Reference A')","IFCINTEGER(17)").replace("#9001));","#9001,#9020));");
 const path=join(dir,edition.toLowerCase()+"-private.ifc");
 if (!compare) await writeFile(path,input,{flag:"wx"});
 else {
  assert.equal(await readFile(path,"utf8"),input);
  const bytes=await readFile(process.argv[3+index]!);
  const expected=Buffer.from(input.replace("IFCINTEGER(17)","IFCINTEGER("+value+")").replace("IFCBOOLEAN(.F.)","IFCBOOLEAN(.T.)"));
  assert.deepEqual(bytes,expected);
  console.log(JSON.stringify({edition,value,boolean:true,records:[...expected.toString().matchAll(/^#[0-9]+=/gm)].length,sha256:createHash("sha256").update(bytes).digest("hex")}));
 }
}
