/** 🧪️ Contract: a `cargo` command's used sources are known before it runs, from the manifests alone: the local crate closure of the named packages with every manifest it read, the lock files above them and the cargo configuration, so the verdict and the publication guard cover the selected closure instead of the whole checkout (independent oracle `./🐍️.py`, a Python TOML reader that walks the path dependencies).
 * @see ../🟦️.ts `snapshotUsedOfOperationV1` */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,resolve} from "node:path";
import {fileURLToPath} from "node:url";
import {requireTestToolV1} from "../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};
import {snapshotCargoSelectionV1,snapshotEditHealthScopeV1,snapshotUsedOfOperationV1} from "../🟦️.ts";

const here=dirname(fileURLToPath(import.meta.url)),oracle=JSON.parse(Bun.spawnSync([requireTestToolV1("python"),"-I",join(here,"🐍️.py"),join(here,"🔣️.json")]).stdout.toString()) as Record<string,string[]>;
const order=(left:string,right:string)=>Buffer.compare(Buffer.from(left),Buffer.from(right));

test("the used sources of cargo equal the independent walk of the path dependencies, and an unselected command stays unrecorded",()=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"semio-cargo-used-")));
 try{
  for(const [path,text] of Object.entries(fixture.files)){mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);}
  for(const row of fixture.cases){
   const request={root,cwd:resolve(root,row.cwd),operation:row.operation,arguments:["cargo","--",...row.operation.slice(1)]};
   const used=snapshotUsedOfOperationV1(request);
   expect(used,row.id).toEqual(oracle[row.id]!.slice().sort(order));
   expect(used.every(path=>!path.startsWith("other/")),row.id).toBe(true);
   expect(snapshotCargoSelectionV1(request)===undefined,row.id).toBe(row.packages===null);
  }
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the edit health proof of a cargo command is unchanged by the shared selection: the crate directories of both lanes",()=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"semio-cargo-health-")));
 try{
  for(const [path,text] of Object.entries(fixture.files)){mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);}
  const scope=snapshotEditHealthScopeV1({root,cwd:join(root,"✏️s"),operation:["cargo","check","-p","a"]});
  expect(scope).toEqual({version:1,proof:"cargo-packages",lanes:{typescript:{files:[],directories:["✏️s/a","✏️s/b"],above:false},rust:{files:[],directories:["✏️s/a","✏️s/b"]}}});
  expect(snapshotEditHealthScopeV1({root,cwd:join(root,"✏️s"),operation:["cargo","check"]})).toBeUndefined();
 }finally{rmSync(root,{recursive:true,force:true});}
});
