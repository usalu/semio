/** 🏷️ Contract: a folder set aside gets its origin note beside it, never inside; the form is the one the collector reads, the partition is the id of the cache policy, and a note that cannot be written changes nothing but one line.
 * @see ../🟦️.ts
 * @see ./🏷️origin.json */
import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{existsSync,lstatSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,realpathSync,renameSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{basename,join}from"node:path";
import Ajv from"ajv";
import{testPythonV1}from"../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import type{PartitionUseV1}from"../../🔎️holders/🟨️.mjs";
import{guardedPartitionMoveV1,PARTITION_ORIGIN_FORM_V1,type PartitionMovePortsV1}from"../🟦️.ts";
import schema from"../🧬️schema/🔣️.json";
import collector from"../../../../../🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🧬️schema/🔣️.json";
import corpus from"./🏷️origin.json";

const run=(row:(typeof corpus.cases)[number])=>{
 const root=realpathSync(mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"semio-origin-"))),from=join(root,...row.from.split("/")),to=from+"-stranded-1",said:string[]=[];
 try{
  mkdirSync(join(from,"m"),{recursive:true});writeFileSync(join(from,"m","x"),"x");
  if(row.blocked)mkdirSync(join(to+".origin.json","taken"),{recursive:true});
  const answers:unknown[]=[...row.answers];let changed:bigint|undefined;
  const ports:PartitionMovePortsV1={use:()=>{if(answers.length===row.answers.length-1)changed=lstatSync(to,{bigint:true}).ctimeNs;return answers.shift()as PartitionUseV1;},now:()=>5000,say:()=>{},warn:line=>said.push(line)};
  const answer=guardedPartitionMoveV1({from,to,...row.origin?{origin:{step:"mover",cause:"stray-write"as const}}:{},move:()=>renameSync(join(from,"m"),to),back:()=>renameSync(to,join(from,"m")),taken:()=>row.taken},ports);
  const file=to+PARTITION_ORIGIN_FORM_V1.suffix,note:unknown=existsSync(file)&&lstatSync(file).isFile()?JSON.parse(readFileSync(file,"utf8")):null;
  if(existsSync(to)){expect(lstatSync(to,{bigint:true}).ctimeNs,row.id).toBe(changed!);expect(readdirSync(to),row.id).toEqual(["x"]);}
  expect(readdirSync(join(from,"..")).filter(name=>name.startsWith(basename(file)+".")),row.id).toEqual([]);
  return{note,said,moved:answer.moved};
 }finally{rmSync(root,{recursive:true,force:true});}
};

test("every case leaves the declared note or none, and only an unwritable note says a line",()=>{
 const validate=new Ajv({strict:false}).compile(schema.definitions.OriginNote);
 for(const row of corpus.cases){
  const{note,said,moved}=run(row);
  expect(note,row.id).toEqual(row.note);
  if(note!==null)expect(validate(note),row.id).toBe(true);
  expect(said.length,row.id).toBe(row.blocked?1:0);
  if(row.blocked){expect(moved,row.id).toBe(true);expect(said[0],row.id).toMatch(/could not be written .* \/ .*ließ sich nicht schreiben/u);}
 }
});

test("the notes equal an independent Python model",()=>{
 const policy=join(import.meta.dir,"..","..","..","..","..","🛍️products","🦑️repo","🔨️modules","📚️library","⚡️caching","💾️storage","🔒️enforcement","📦️budget","🔣️policy.json");
 const result=spawnSync(testPythonV1()??"python3",["-I",join(import.meta.dir,"🏷️origin.py"),policy],{input:JSON.stringify(corpus.cases),encoding:"utf8"});
 expect(result.status,result.stderr).toBe(0);
 expect(JSON.parse(result.stdout)).toEqual(corpus.cases.map(row=>row.note));
});

test("the form is the one the collector reads: the stated one, and that of its schema once the collector declares it",()=>{
 expect(PARTITION_ORIGIN_FORM_V1).toEqual(corpus.reader);
 const declared=/"retainedOriginSuffix":("[^"]*")[^}]*?"retainedCauses":(\[[^\]]*\])/u.exec(JSON.stringify(collector));
 if(declared!==null)expect([JSON.parse(declared[1]!),JSON.parse(declared[2]!)]).toEqual([PARTITION_ORIGIN_FORM_V1.suffix,PARTITION_ORIGIN_FORM_V1.causes]);
});
