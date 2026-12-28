/** 🧭️ Contract: the typed findings of a Cargo workspace verification validate against their schema, the unhealable ones (two crates claiming one name, a crate without a name, a package two workspaces list without a decidable owner) are told from the healable ones, and every finding is said in English and German.
 * @see ../🧬️schema/🔣️.json
 * @see ./🧫️fixtures/🔣️.json */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,readFileSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {cargoMembershipFindingsV1,cargoWorkspaceForManifest,cargoWorkspaceForManifestReadingV1,healCargoMembershipV1} from "../../🟦️.ts";
import twoOwners from "./👯️two-owners.json" with {type:"json"};
import Ajv from "ajv";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {withProgressSinkV1,renderProgressV1,type ProgressEventV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/📣️progress/🟦️.ts";
import {cargoMembershipUnhealableV1,sayCargoMembershipFindingsV1,type CargoMembershipFindingV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import rows from "./🧫️fixtures/🔣️.json" with {type:"json"};

const findings=rows.map(row=>row.finding) as CargoMembershipFindingV1[],python=testPythonV1()??"python3";
const oracle=`
import json,sys
print(json.dumps([row["finding"]["kind"] not in ("nameless","duplicate-name") and not (row["finding"]["kind"]=="listed-twice" and row["finding"]["owner"] is None) for row in json.load(sys.stdin)]))
`;

test("every fixture finding validates against the schema and a malformed one does not",()=>{
 const validate=new Ajv({strict:false}).compile(schema);
 expect(validate(findings),JSON.stringify(validate.errors)).toBe(true);
 expect(validate([{kind:"order",workspace:"."},{kind:"dangling",workspace:".",member:"x",reason:"gone"}])).toBe(false);
 expect(validate([{kind:"duplicate-name",workspace:".",name:"a",manifests:["only/Cargo.toml"]}])).toBe(false);
});

test("the unhealable findings are the ones a human must decide, and Python agrees",()=>{
 const run=spawnSync(python,["-I","-c",oracle],{input:JSON.stringify(rows),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const healable=JSON.parse(run.stdout) as boolean[];
 expect(healable).toEqual(rows.map(row=>row.healable));
 expect(cargoMembershipUnhealableV1(findings)).toEqual(findings.filter((_,index)=>!healable[index]));
 expect(cargoMembershipUnhealableV1([])).toEqual([]);
});

test("every finding is said as one error line in both languages",()=>{
 const events:ProgressEventV1[]=[];
 withProgressSinkV1(event=>{events.push(event);},()=>sayCargoMembershipFindingsV1(findings));
 expect(events.map(event=>event.level)).toEqual(rows.map(()=>"error"));
 expect(events.map(event=>renderProgressV1(event,"en"))).toEqual(rows.map(row=>row.en));
 expect(events.map(event=>renderProgressV1(event,"de"))).toEqual(rows.map(row=>row.de));
});

/** 🐍️ The ownership model in Python: from the parsed documents alone, the packages two workspaces list, their owner (own `workspace` key, else the nearest folder above with a [workspace]) and the exact lines that are wrong. */
const ownership=`
import fnmatch,json,posixpath,sys
documents=json.load(sys.stdin)
def folder(path): return posixpath.dirname(path) or "."
tables={folder(p):d["workspace"] for p,d in documents.items() if "workspace" in d}
packages={folder(p):d["package"] for p,d in documents.items() if "package" in d}
def join(a,b): return posixpath.normpath(posixpath.join(a,b))
def matches(pattern,path):
    a,b=pattern.split("/"),path.split("/")
    return len(a)==len(b) and all(fnmatch.fnmatchcase(y,x) for x,y in zip(a,b))
def owner(directory,package):
    if "workspace" in package:
        named=join(directory,package["workspace"])
        return named if named in tables else None
    while directory not in tables: directory=folder(directory)
    return directory
pairs,wrong=[],{}
for directory in sorted(packages):
    listings=[]
    for base in sorted(tables,key=lambda d:(d!=".",d)):
        members=tables[base].get("members",[])
        local=posixpath.relpath(directory,base)
        if local in members: listings.append({"workspace":base,"entry":local});continue
        if any(directory==join(base,e) or directory.startswith(join(base,e)+"/") for e in tables[base].get("exclude",[])): continue
        listings+=[{"workspace":base,"entry":e} for e in members if "*" in e and matches(e,local)]
    if len(listings)<2: continue
    found=owner(directory,packages[directory])
    pairs.append({"manifest":directory+"/Cargo.toml","name":packages[directory]["name"],"listings":listings,"owner":found})
    for row in listings:
        if found is not None and row["workspace"]!=found: wrong.setdefault(row["workspace"],[]).append(row["entry"])
print(json.dumps({"pairs":pairs,"wrong":wrong}))
`;

const plant=(files:Readonly<Record<string,string>>):string=>{
 const base=process.env.SEMIO_TEST_ARTIFACT_DIR||tmpdir();mkdirSync(base,{recursive:true});const root=mkdtempSync(join(base,"two-owners-"));
 for(const[path,text]of Object.entries(files)){mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);}
 return root;
};
const members=(root:string,path:string):string[]=>(Bun.TOML.parse(readFileSync(join(root,path),"utf8")) as {workspace:{members:string[]}}).workspace.members;

for(const row of twoOwners)test("listed by two workspaces: "+row.name,async()=>{
 const files=row.files as unknown as Record<string,string>,root=plant(files),listed=()=>cargoMembershipFindingsV1(root).filter(finding=>finding.kind==="listed-twice");
 const documents=Object.fromEntries(Object.entries(files).filter(([path])=>path.endsWith("Cargo.toml")).map(([path,text])=>[path,Bun.TOML.parse(text)])),model=spawnSync(python,["-I","-c",ownership],{input:JSON.stringify(documents),encoding:"utf8"});
 expect(model.status,model.stderr).toBe(0);
 const answer=JSON.parse(model.stdout) as {pairs:unknown[];wrong:Record<string,string[]>};
 expect(listed().map(({kind:_,workspace:_workspace,...pair})=>pair)).toEqual(row.pairs as never);
 expect(answer.pairs).toEqual(row.pairs);
 const validate=new Ajv({strict:false}).compile(schema);expect(validate(listed()),JSON.stringify(validate.errors)).toBe(true);
 const heal=()=>healCargoMembershipV1(root,["build","--manifest-path",join(root,"Cargo.toml")],root,{},{signal:new AbortController().signal} as never,{lock:async()=>{},report:()=>{}});
 const events:ProgressEventV1[]=[],outcome=await (async()=>{let result:Promise<readonly CargoMembershipFindingV1[]>|undefined;withProgressSinkV1(event=>{events.push(event);},()=>{result=heal();});return result!.then(healed=>({healed,refused:false}),()=>({healed:[] as readonly CargoMembershipFindingV1[],refused:true}));})();
 expect(outcome.refused).toBe(row.refused);
 for(const[path,expected]of Object.entries(row.members))expect(members(root,path),path).toEqual(expected as string[]);
 for(const[path,expected]of Object.entries((row as {texts?:Record<string,string>}).texts??{}))expect(readFileSync(join(root,path),"utf8"),path).toBe(expected);
 for(const[path,text]of Object.entries(files))if(path.endsWith("Cargo.toml")&&!(path in row.members))expect(readFileSync(join(root,path),"utf8"),path).toBe(text);
 const left=(row as {left?:string[]}).left??[];
 if(!row.refused){
  expect(listed().map(finding=>finding.manifest)).toEqual(left);
  expect(outcome.healed.flatMap(finding=>finding.kind==="listed-twice"?[finding.manifest]:[])).toEqual(row.pairs.map(pair=>pair.manifest).filter(manifest=>!left.includes(manifest)));
  for(const[workspace,entries]of Object.entries(answer.wrong)){const path=workspace==="."?"Cargo.toml":workspace+"/Cargo.toml";if(!left.length)for(const entry of entries)expect(members(root,path),path).not.toContain(entry);}
 }
});

test("the workspace selection over a reader in memory answers what it answers over the disk",()=>{
 const answer=(select:()=>{directory:string}):string=>{try{return select().directory;}catch{return "refused";}};
 let asked=0;
 for(const row of twoOwners){
  const files=row.files as unknown as Record<string,string>,root=plant(files);
  for(const manifest of Object.keys(files).filter(path=>path.endsWith("Cargo.toml"))){asked++;expect(answer(()=>cargoWorkspaceForManifestReadingV1(manifest,path=>files[path])),row.name+" "+manifest).toBe(answer(()=>cargoWorkspaceForManifest(root,manifest)));}
 }
 expect(asked).toBeGreaterThan(30);
 const escaping={"p/Cargo.toml":'[package]\nname="p"\nworkspace="../.."\n'} as Record<string,string>;
 expect(()=>cargoWorkspaceForManifestReadingV1("p/Cargo.toml",path=>escaping[path])).toThrow(/escapes/u);
});
