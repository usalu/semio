/** 🪈️ Optional fleet metadata must never wait for a FIFO writer. */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {requireTestToolV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import rows from "./🔣️.json" with {type:"json"};

test("fleet denial and cost reads reject named pipes",()=>{
 const base=mkdtempSync(join(tmpdir(),"fleet-bounded-")),db=new Database(":memory:"),client=pathToFileURL(resolve(import.meta.dir,"../../📡️client/🟦️.ts")).href,fleet=pathToFileURL(resolve(import.meta.dir,"../../🟦️.ts")).href;
 try{for(const [index,row] of rows.entries()){
  if(row.file==="fifo"&&process.platform==="win32")continue;
  const root=join(base,String(index)),state=join(root,"fl"),slot="a".repeat(64),path=row.kind==="denied"?join(state,"denied"):join(state,"cost","aa",slot);mkdirSync(join(path,".."),{recursive:true});
  if(row.file==="fifo"){const made=spawnSync(requireTestToolV1("python"),["-I","-c","import os,sys;os.mkfifo(sys.argv[1])",path],{encoding:"utf8"});expect(made.status,made.stderr).toBe(0);}else{writeFileSync(path,row.content);if(row.file==="stale"){const when=new Date(Date.now()-60000);utimesSync(path,when,when);}}
  const oracle=db.query("select case when ? in ('fifo','stale') then null when ? = 'cost' then cast(? as integer) else ? end as v").get(row.file,row.kind,row.content,row.content) as {v:string|number|null};
  const expected=row.kind==="denied"?(oracle.v==="identity"?"denied":"ok"):oracle.v;expect(expected).toBe(row.expect);
  const code=`import {createFleetClientV1} from ${JSON.stringify(client)};import {knownCostV1} from ${JSON.stringify(fleet)};const root=process.argv[1],kind=process.argv[2];if(kind==="denied"){const client=createFleetClientV1({endpoint:"http://127.0.0.1:1",instance:"test",token:undefined,upload:true,timeoutMilliseconds:100,retries:0,stateDirectory:root+"/fl",signedRoot:undefined,identity:"identity"});console.log(JSON.stringify(client.state()));}else console.log(JSON.stringify(knownCostV1({root,slot:"a".repeat(64)})??null));`;
  const run=spawnSync(process.execPath,["-e",code,root,row.kind],{encoding:"utf8",timeout:1500,killSignal:"SIGKILL"});expect(run.status,`${row.kind}/${row.file}: ${run.error??run.stderr}`).toBe(0);expect(JSON.parse(run.stdout)).toBe(row.expect);
 }}finally{db.close();rmSync(base,{recursive:true,force:true});}
});
