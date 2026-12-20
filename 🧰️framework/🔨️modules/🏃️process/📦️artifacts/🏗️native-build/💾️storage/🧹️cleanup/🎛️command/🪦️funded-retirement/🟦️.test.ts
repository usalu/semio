import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtempSync,rmSync,symlinkSync,writeFileSync,mkdirSync,readFileSync,unlinkSync,rmdirSync} from "node:fs";
import {join} from "node:path";
import ts from "typescript";
import schema from "./🔣️schema.json" with {type:"json"};
import cases from "./🔣️cases.json" with {type:"json"};
import roster from "./🔣️roster.json" with {type:"json"};
import continuation from "./🔣️continuation.json" with {type:"json"};
import paths from "./🔣️paths.json" with {type:"json"};
import {capturePersistentFundedRetirementRosterV1,requirePersistentFundedRetirementProjectedPathsV1,classifyPersistentFundedRetirementContinuationV1,classifyPersistentFundedRetirementRosterV1,requirePersistentFundedRetirementSettledV1} from "./🟦️.ts";

test.each(cases)("funded retirement open gate: $name",row=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"funded-gate-")),directory=join(root,"child"),p=schema.definitions.Protocol.const;
 const names={record:directory+p.recordSuffix,pending:directory+p.pendingSuffix,quarantine:directory+p.quarantineSuffix};
 using db=new Database(":memory:");
 try{
  for(const name of row.entries){const file=names[name as keyof typeof names];if(name==="quarantine")mkdirSync(file);else if(name==="pending")symlinkSync(join(root,"absent"),file);else writeFileSync(file,"not trusted");}
  const expected=db.query("select case when ?1 > 0 then 1 else 0 end blocked").get(row.entries.length) as {blocked:number};
  expect(Boolean(expected.blocked)).toBe(row.blocked);
  if(row.blocked)expect(()=>requirePersistentFundedRetirementSettledV1(directory)).toThrow();else expect(()=>requirePersistentFundedRetirementSettledV1(directory)).not.toThrow();
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("mounted open checks retirement after both shared and exclusive lease acquisition",()=>{
 const source=ts.createSourceFile("command.ts",readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true);
 const owner=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="openPersistentNativeImageBodyV1");if(!owner)throw Error("Mounted open owner missing");
 const body=owner.getText(source),shared=body.indexOf('receiver.guard=await persistentGuard(receiver,"shared"'),sharedGate=body.indexOf("requirePersistentFundedRetirementSettledV1(directory)",shared),sharedInspect=body.indexOf("inspectPersistentReceiver(receiver,workControl)",shared),writer=body.indexOf('receiver.guard=carried?carried.lease:await persistentGuard(receiver,"exclusive"'),writerProof=body.indexOf("requireResourceLeaseWriterProofV1(",writer),writerGate=body.indexOf("requirePersistentFundedRetirementSettledV1(directory)",writer),writerInspect=body.indexOf("inspectPersistentReceiver(receiver,body)",writer);
 expect(shared).toBeGreaterThan(-1);expect(sharedGate).toBeGreaterThan(shared);expect(sharedGate).toBeLessThan(sharedInspect);
 expect(writer).toBeGreaterThan(-1);expect(writerProof).toBeGreaterThan(writer);expect(writerGate).toBeGreaterThan(writerProof);expect(writerGate).toBeLessThan(writerInspect);
});

test("ordinary long paths remain openable and existing long sidecars still block",()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"funded-long-"));
 try{
  const directory=join(root,"x".repeat(240-root.length-1)),record=directory+schema.definitions.Protocol.const.recordSuffix;
  expect(record.length).toBeGreaterThan(256);
  expect(()=>requirePersistentFundedRetirementSettledV1(directory)).not.toThrow();
  writeFileSync(record,"untrusted");
  expect(()=>requirePersistentFundedRetirementSettledV1(directory)).toThrow();
 }finally{rmSync(root,{recursive:true,force:true});}
});

test.each(roster.cases)("funded retirement roster: $name",row=>{
 const expected=roster.expected.filter(entry=>!("omitStage" in row&&row.omitStage&&entry.name==="substrate-birth.json")),actual=row.remaining.map(name=>{const entry=expected.find(item=>item.name===name)??{name,kind:"file",device:"1",inode:"99",mode:33152,size:"1"};const mapped="rebound" in row&&row.rebound?{...entry,device:("split" in row&&row.split===name)?"3":"2"}:entry;return name===("alter" in row?row.alter:undefined)?{...mapped,inode:"999"}:mapped;});
 using db=new Database(":memory:");
 db.run("create table wanted (name text primary key, kind text, device text, inode text, mode integer, size text, step integer)");db.run("create table seen (name text primary key, kind text, device text, inode text, mode integer, size text)");
 const order=["fixed.dmg","m","substrate-birth.json","image.json",""];for(const entry of expected)db.query("insert into wanted values (?,?,?,?,?,?,?)").run(entry.name,entry.kind,entry.device,entry.inode,entry.mode,entry.size,order.indexOf(entry.name));
 for(const entry of actual)db.query("insert into seen values (?,?,?,?,?,?)").run(entry.name,entry.kind,entry.device,entry.inode,entry.mode,entry.size);
 const oracle=db.query("select case when exists(select 1 from seen s left join wanted w using(name) where w.name is null or s.kind!=w.kind or (not ?1 and s.device!=w.device) or s.inode!=w.inode or s.mode!=w.mode or s.size!=w.size) or exists(select 1 from wanted a join wanted b on a.step<b.step join seen sa on sa.name=a.name left join seen sb on sb.name=b.name where sb.name is null) or exists(select 1 from wanted a join wanted b on a.name!=b.name join seen sa on sa.name=a.name join seen sb on sb.name=b.name where (a.device=b.device)!=(sa.device=sb.device)) then 'refuse' else coalesce((select name from wanted where name in (select name from seen) order by step limit 1),'done') end verdict").get("proof" in row&&row.proof?1:0) as {verdict:string};
 const verdict=classifyPersistentFundedRetirementRosterV1(expected as never,actual as never,"proof" in row&&row.proof===true);
 expect(verdict).toBe(oracle.verdict);expect(verdict).toBe(row.next===null?"done":row.next);
});

test("detached roster capture preserves identity and refuses foreign or linked entries",()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"funded-roster-")),directory=join(root,"child");
 try{
  mkdirSync(directory);mkdirSync(join(directory,"m"));writeFileSync(join(directory,"fixed.dmg"),"image");writeFileSync(join(directory,"image.json"),"receipt");
  const expected=capturePersistentFundedRetirementRosterV1(directory);expect(classifyPersistentFundedRetirementRosterV1(expected,expected)).toBe("fixed.dmg");
  writeFileSync(join(directory,"foreign"),"x");expect(()=>capturePersistentFundedRetirementRosterV1(directory)).toThrow();rmSync(join(directory,"foreign"));
  symlinkSync(join(root,"absent"),join(directory,"substrate-birth.json"));expect(()=>capturePersistentFundedRetirementRosterV1(directory)).toThrow();
 }finally{rmSync(root,{recursive:true,force:true});}
});

test.each(continuation)("funded retirement continuation: $name",row=>{
 using db=new Database(":memory:");
 const f=row.facts,oracle=db.query("select case when not ?1 or (?2 and ?3) or ?4='changed' or (?5 and ?4='absent' and ?6!='absent') or (not ?5 and ?4!='absent') or (?6='absent' and (?2 or ?3)) then 'refuse' when ?6='absent' then 'settle' when ?2 then 'quarantine' when ?3 then 'continue' else 'publish-absent' end verdict").get(f.authenticated?1:0,f.original?1:0,f.quarantine?1:0,f.claim,f.claimRequired?1:0,f.phase) as {verdict:string};
 expect(classifyPersistentFundedRetirementContinuationV1(f)).toBe(oracle.verdict);expect(oracle.verdict).toBe(row.next);
});

test("detached roster recognizes every interrupted unlink boundary",()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"funded-steps-")),directory=join(root,"child"),order=["fixed.dmg","m","substrate-birth.json","image.json",""];
 try{
  mkdirSync(directory);mkdirSync(join(directory,"m"));for(const name of ["fixed.dmg","substrate-birth.json","image.json"])writeFileSync(join(directory,name),name);
  const expected=capturePersistentFundedRetirementRosterV1(directory);
  for(const name of order){expect(classifyPersistentFundedRetirementRosterV1(expected,capturePersistentFundedRetirementRosterV1(directory))).toBe(name);const target=name?join(directory,name):directory;if(name==="m"||name==="")rmdirSync(target);else unlinkSync(target);}
  expect(classifyPersistentFundedRetirementRosterV1(expected,capturePersistentFundedRetirementRosterV1(directory))).toBe("done");
 }finally{rmSync(root,{recursive:true,force:true});}
});

test.each(paths)("projected quarantine path: $name / $delta",row=>{
 const suffix=schema.definitions.Protocol.const.quarantineSuffix,base=process.cwd(),length=schema.definitions.Protocol.const.maximumPathCharacters-suffix.length-1-row.name.length+row.delta,directory=join(base,"x".repeat(length-base.length-1));
 expect(join(directory+suffix,row.name).length).toBe(schema.definitions.Protocol.const.maximumPathCharacters+row.delta);
 if(row.accepted)expect(()=>requirePersistentFundedRetirementProjectedPathsV1(directory,[row.name])).not.toThrow();else expect(()=>requirePersistentFundedRetirementProjectedPathsV1(directory,[row.name])).toThrow();
});

test("funded publisher and replay check projected paths before effects",()=>{
 const source=ts.createSourceFile("command.ts",readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true);
 for(const [name,effect] of [["preparePersistentFundedRetirementV1","publishFundedRetirementIntentV1"],["continuePersistentFundedRetirementV1","renameSync"]]){
  const owner=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text===name);if(!owner)throw Error("Mounted funded owner missing");const body=owner.getText(source),gate=body.indexOf("requirePersistentFundedRetirementProjectedPathsV1(");expect(gate).toBeGreaterThan(-1);expect(gate).toBeLessThan(body.indexOf(effect));
 }
});
