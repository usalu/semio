/** 📏️ Measures the Cargo preparation plan of a synthetic repository workspace before (`cargo-before.ts`, the whole-roster binding) and after (the live module, the closure-scoped binding): wall time, physical operations and directory listings per case, at the size of the real repository (700 members by default).
 * Run: repo test-file -- <this file> (members: SEMIO_SCOPED_PREPARATION_GROUPS x 25). */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,writeFileSync} from "node:fs";
import {dirname,join,relative} from "node:path";
import fixture from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🧪️tests/🪶️scoped-preparation/🔣️.json" with {type:"json"};
import * as before from "./cargo-before.ts";
import * as after from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🟦️.ts";

const shape={...fixture.root,groups:Number(process.env.SEMIO_SCOPED_PREPARATION_GROUPS)||28};
const put=(root:string,path:string,body:string)=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),body);};
const manifest=(name:string,paths:readonly string[],alias:readonly string[])=>`[package]\nname="${name}"\nversion="0.1.0"\nedition="2021"\n[lib]\npath="lib.rs"\n[dependencies]\n${paths.map((path,index)=>`${alias[index]}={path="${path}"}\n`).join("")}`;
function corpus():string{
 const output=process.env.SEMIO_TEST_ARTIFACT_DIR!;mkdirSync(output,{recursive:true});const root=mkdtempSync(join(output,"measure-preparation-"));
 put(root,"Cargo.toml",`[workspace]\nresolver="2"\nmembers=${JSON.stringify(Array.from({length:shape.groups*shape.perGroup},(_,at)=>`libs/${Math.floor(at/shape.perGroup)}/${at%shape.perGroup}`))}\n`);
 for(let group=0;group<shape.groups;group++)for(let index=0;index<shape.perGroup;index++){const uses=index%shape.chain&&index>0?[`lib-${group}-${index-1}`]:[];put(root,`libs/${group}/${index}/Cargo.toml`,manifest(`lib-${group}-${index}`,uses.map(()=>`../${index-1}`),uses));put(root,`libs/${group}/${index}/lib.rs`,"pub fn f(){}\n");}
 const nested=fixture.nested;put(root,`${nested.directory}/Cargo.toml`,`[workspace]\nresolver="2"\nmembers=${JSON.stringify(nested.members)}\n`);
 for(const row of nested.packages){const directory=`${nested.directory}/crates/${row.name}`,paths=row.uses.map(name=>{const lib=/^lib-(\d+)-(\d+)$/u.exec(name);return lib?relative(join(root,directory),join(root,`libs/${lib[1]}/${lib[2]}`)):`../${name}`;});put(root,`${directory}/Cargo.toml`,manifest(row.name,paths,row.uses));put(root,`${directory}/lib.rs`,"pub fn f(){}\n");}
 return root;
}
test("preparation plan before and after",()=>{
 const root=corpus(),rows:unknown[]=[];
 for(const row of fixture.cases)for(const [label,module] of [["before",before],["after",after]] as const){
  const observations:Map<string,{operation:string;path:string}>=new Map(),selected=module.cargoWorkspaceForManifest(root,row.manifest),times:number[]=[];
  let result!:ReturnType<typeof after.prepareCargoOwners>;
  for(let run=0;run<3;run++){observations.clear();const started=performance.now();result=module.prepareCargoOwners(root,selected,row.names,undefined,observations as never);times.push(performance.now()-started);}
  rows.push({case:row.id,label,members:shape.groups*shape.perGroup,medianMilliseconds:Math.round([...times].sort((a,b)=>a-b)[1]!),firstMilliseconds:Math.round(times[0]!),physical:observations.size,listings:[...observations.values()].filter(step=>step.operation==="list").length,rosterRows:Object.values(result.inventories).reduce((sum,list)=>sum+list.length,0)});
 }
 process.stderr.write("[measure-preparation] "+JSON.stringify(rows)+"\n");expect(rows.length).toBe(fixture.cases.length*2);
});
