/** 🔗️ Keeps authored source links in the cut and omits interrupted dependency publication stages. */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join,relative,sep} from "node:path";
import {captureCheckoutSnapshotV1,checkoutSnapshotProtocolV1} from "../🟦️.ts";
import {makeTestTreeWritableV1, requireTestToolV1} from "../../../🧪️testing/🧰️toolchain/🟦️.ts";
import cases from "./dependency-binding-stage.json" with {type:"json"};

const pythonOracle=String.raw`import json,pathlib,re,sys
workspace,machine,legacy=map(pathlib.Path,sys.argv[1:4])
result=[]
for package in {manifest.parent for manifest in workspace.rglob("package.json")}:
 for entry in package.iterdir():
  if not (entry.is_symlink() or getattr(entry,"is_junction",lambda: False)()) or not re.fullmatch(r"[.][a-f0-9]{11}",entry.name):
   continue
  target=pathlib.Path(str(entry.readlink()).removeprefix(chr(92)*2+"?"+chr(92)))
  for root in (legacy,machine):
   try:
    parts=target.relative_to(root).parts
   except ValueError:
    continue
   if re.fullmatch(r"j/[a-f0-9]{20}/(?:w/(?:0|[1-9][0-9]*)/)?node_modules","/".join(parts)):
    result.append(entry.relative_to(workspace).as_posix())
    break
print(json.dumps(sorted(result)))`;

test("a source cut omits only the reserved dependency link of a package owner",async()=>{
 const scratch=realpathSync(mkdtempSync(join(tmpdir(),"cs-dep-")));
 const workspace=join(scratch,"w"),state=join(scratch,"s"),machine=join(scratch,"machine"),legacy=join(workspace,".cache","b","d","m");
 const store={machine:join(machine,"b","d","m"),legacy,other:join(scratch,"outside")};
 const prior=process.env.SEMIO_MACHINE_STATE_DIRECTORY;
 process.env.SEMIO_MACHINE_STATE_DIRECTORY=machine;
 try{
  for(const [index,row] of cases.entries()){
   const owner=join(workspace,...row.owner.split("/")),path=join(owner,row.endpoint),target=join(store[row.workspace as keyof typeof store],...row.suffix.split("/"));
   mkdirSync(owner,{recursive:true});
   mkdirSync(target,{recursive:true});
   for(const manifest of row.manifests)writeFileSync(join(owner,manifest),manifest==="package.json"?JSON.stringify({name:"case-"+index}):"[package]\nname = \"case-"+index+"\"\n");
   if(row.symlink)symlinkSync(target,path,process.platform==="win32"?"junction":"dir");else writeFileSync(path,"authored");
  }
  rmSync(legacy,{recursive:true});
  const python=requireTestToolV1("python");
  const independently=spawnSync(python,["-I","-c",pythonOracle,workspace,store.machine,legacy],{encoding:"utf8"});
  expect(independently.status,independently.stderr).toBe(0);
  const expected=cases.flatMap(row=>row.excluded?[row.owner+"/"+row.endpoint]:[]).sort();
  expect(JSON.parse(independently.stdout)).toEqual(expected);
  const request={workspace,state,entries:[...new Set(cases.map(row=>row.owner.split("/")[0]!))],environment:{SEMIO_LANGUAGE:"en"},retention:{minimumFreeBytes:0},observation:{settleMilliseconds:0}};
  const unfiltered=await captureCheckoutSnapshotV1(request);
  const filtered=await captureCheckoutSnapshotV1({...request,omitGeneratedOutputLinks:true,omitGeneratedDependencyBindingLink:path=>expected.includes(relative(workspace,path).split(sep).join("/"))});
  const rowsOf=(snapshot:{root:string})=>readFileSync(join(snapshot.root,checkoutSnapshotProtocolV1().rowsName),"utf8").split("\n").filter(Boolean).map(line=>{const [kind,path]=line.split("\t");return {kind:kind==="l"?"link":"file",path:path!};});
  const filteredRows=rowsOf(filtered),paths=new Set(filteredRows.map(row=>row.path));
  expect(rowsOf(unfiltered).map(row=>row.path).filter(path=>!paths.has(path)).sort()).toEqual(expected);
  for(const authored of cases.filter(row=>!row.excluded))expect(filteredRows.find(row=>row.path===authored.owner+"/"+authored.endpoint)?.kind).toBe(authored.symlink?"link":"file");
 }finally{
  if(prior===undefined)delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;
  else process.env.SEMIO_MACHINE_STATE_DIRECTORY=prior;
  makeTestTreeWritableV1(scratch);rmSync(scratch,{recursive:true,force:true});
 }
});
