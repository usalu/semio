/** 🫴️ Contract: publishing a member list never adds a package to a workspace its manifest does not name, on a complete tree, on a tree that is behind, and while the named workspace's manifest has not arrived. A Python model decides the same cases.
 * @see ./🔣️.json */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,resolve} from "node:path";
import {machinePathV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {healCargoMembershipV1,publishCargoWorkspaceMemberships} from "../../../🟦️.ts";
import fixtures from "./🔣️.json" with {type:"json"};

type Row=(typeof fixtures.cases)[number];
const python=testPythonV1()??"python3",origin="g1-m21";
const model=`
import json,posixpath,sys
row=json.load(sys.stdin)
workspaces={".","fw"} if row["framework"] else {"."}
def owner(package):
    directory,key=package["directory"],package["workspace"]
    if key is not None:
        named=posixpath.normpath(posixpath.join(directory,key))
        return named if named in workspaces else None
    while directory not in workspaces: directory=posixpath.dirname(directory) or "."
    return directory
present=[p["directory"] for p in row["packages"]]
behind=(row["waiting"] or 0)>32
healed=[p["directory"] for p in row["packages"] if owner(p)=="."]+[m for m in row["root"] if m not in present]
print(json.dumps(sorted(row["root"] if behind else healed)))
`;

function plant(row:Row):string{
 const base=process.env.SEMIO_TEST_ARTIFACT_DIR||tmpdir();mkdirSync(base,{recursive:true});
 const root=mkdtempSync(join(base,"named-workspace-")),write=(file:string,text:string):void=>{mkdirSync(dirname(resolve(root,file)),{recursive:true});writeFileSync(resolve(root,file),text);};
 const inside=row.packages.map(pkg=>pkg.directory).filter(directory=>directory.startsWith("fw/")).map(directory=>directory.slice("fw/".length));
 write("Cargo.toml",`[workspace]\nresolver="2"\nmembers=${JSON.stringify(row.root)}\nexclude=["fw"]\n[workspace.metadata.semio.repository]\nschema-version=1\nmember-manifests=["**/Cargo.toml"]\nowner-manifests=["fw/Cargo.toml"]\nexclude-patterns=[]\n`);
 if(row.framework)write("fw/Cargo.toml",`[workspace]\nresolver="2"\nmembers=${JSON.stringify(inside)}\n[workspace.metadata.semio.repository]\nschema-version=1\nmember-manifests=["**/Cargo.toml"]\nowner-manifests=[]\nexclude-patterns=[]\n`);
 for(const pkg of row.packages)write(`${pkg.directory}/Cargo.toml`,`[package]\nname="${pkg.directory.replaceAll("/","-")}"\nversion="0.1.0"\n${pkg.workspace===null?"":`workspace="${pkg.workspace}"\n`}`);
 write(machinePathV1(root,".cache","f","machine.json"),JSON.stringify({version:1,originId:origin,groupId:"g1",storeRoot:join(root,"store")}));
 write("store/v1/origins/g1-m02/segments/000000000000.jsonl","");
 if(row.waiting!==null)write(`store/v1/origins/${origin}/attest.json`,JSON.stringify({version:1,originId:origin,wallMs:Date.now(),sync:true,queue:{incoming:row.waiting,checkout:row.waiting}}));
 return root;
}
const members=(root:string):string[]=>(Bun.TOML.parse(readFileSync(resolve(root,"Cargo.toml"),"utf8")) as {workspace:{members:string[]}}).workspace.members;

for(const row of fixtures.cases)test(row.id,async()=>{
 const answer=spawnSync(python,["-I","-c",model],{input:JSON.stringify(row),encoding:"utf8"});
 expect(answer.status,answer.stderr).toBe(0);
 expect(JSON.parse(answer.stdout)).toEqual(row.expected);
 const published=plant(row),healed=plant(row);
 try{
  publishCargoWorkspaceMemberships(published,"write");
  expect(members(published),"a published list").toEqual(row.expected);
  await healCargoMembershipV1(healed,["build","--manifest-path",join(healed,"Cargo.toml")],healed,{},{signal:new AbortController().signal} as never,{lock:async()=>{},report:()=>{}}).catch(()=>{});
  expect(members(healed),"the healed list, unchanged while a listed member has not arrived").toEqual(row.root.every(member=>row.packages.some(pkg=>pkg.directory===member))?row.expected:row.root);
 }finally{for(const root of[published,healed])rmSync(root,{recursive:true,force:true});}
},60_000);
