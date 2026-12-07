import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,readdirSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {generationProtocolV1 as protocol} from "../../🟦️.ts";
import {retireJavascriptDependencyGenerationFilesV1} from "../../💾️storage/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url)),fixturePath=fileURLToPath(new URL("./🔣️.json",import.meta.url));
const plan=():{written:string[];foreign:string;newest:string[];superseded:string[];agedSuperseded:string[]}=>{const run=spawnSync(testPythonV1()??"python3",["-I",oracle,fixturePath],{encoding:"utf8"});expect(run.status,run.stderr).toBe(0);return JSON.parse(run.stdout);};
const ages=new Map<string,number>([...fixture.consumers.flatMap(row=>row.receipts.map(receipt=>[receipt.sha256,receipt.ageSeconds]as const))]);

test("receipt consumers: a live checkout and a lane that share one generation each keep their newest receipt while their own superseded ones retire",()=>{
 const expected=plan(),store=mkdtempSync(join(tmpdir(),"gr-consumers-")),directory=join(store,protocol.directory),now=Date.now()/1000;
 try{
  mkdirSync(directory,{recursive:true});
  for(const name of [...expected.written,expected.foreign]){const sha=name.split(".")[2]!,age=ages.get(sha)??fixture.foreign.ageSeconds;writeFileSync(join(directory,name),"{broken");utimesSync(join(directory,name),now-age,now-age);}
  retireJavascriptDependencyGenerationFilesV1(store,fixture.scope,fixture.graceMilliseconds);
  const afterGrace=readdirSync(directory).filter(name=>name.endsWith(protocol.receiptSuffix)).sort();
  expect(afterGrace).toEqual([...expected.written.filter(name=>!expected.agedSuperseded.includes(name)),expected.foreign].sort());
  retireJavascriptDependencyGenerationFilesV1(store,fixture.scope);
  const settled=readdirSync(directory).filter(name=>name.endsWith(protocol.receiptSuffix)).sort();
  expect(settled).toEqual([...expected.newest,expected.foreign].sort());
  expect(new Set(settled.map(name=>name.split(".")[1])).size).toBe(fixture.consumers.length);
 }finally{rmSync(store,{recursive:true,force:true});}
});
