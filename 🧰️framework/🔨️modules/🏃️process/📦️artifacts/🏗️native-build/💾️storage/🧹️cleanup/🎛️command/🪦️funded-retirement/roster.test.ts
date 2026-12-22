import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtempSync,mkdirSync,rmSync,rmdirSync,symlinkSync,unlinkSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import commandSchema from "../🧬️schema/🔣️.json" with {type:"json"};
import schema from "./🔣️schema.json" with {type:"json"};
import paths from "./🔣️paths.json" with {type:"json"};
import roster from "./🔣️roster.json" with {type:"json"};
import {capturePersistentFundedRetirementRosterV1,classifyPersistentFundedRetirementRosterV1,requirePersistentFundedRetirementProjectedPathsV1} from "./🟦️.ts";

const scratch=()=>mkdtempSync(join(resolve(process.env.SEMIO_TEST_ARTIFACT_DIR!),"fr-roster-"));
const populate=(directory:string,names:readonly string[])=>{mkdirSync(directory);mkdirSync(join(directory,"m"));for(const name of names)writeFileSync(join(directory,name),name==="custody.json"?'{"version":1,"custody":"published"}\n':name);};

test("declared protocol filenames are the roster order",()=>{
 const declared=[commandSchema.definitions.FundedStageReceiptProtocol.const.filename,commandSchema.definitions.ImageCustodyRecordProtocol.const.filename];
 for(const name of declared)expect(roster.order).toContain(name);
 expect(roster.order.indexOf("substrate-birth.json")).toBeLessThan(roster.order.indexOf("custody.json"));expect(roster.order.indexOf("custody.json")).toBeLessThan(roster.order.indexOf("m"));
});

test.each(roster.cases)("funded retirement roster: $name",row=>{
 const omit=new Set("omit" in row?row.omit:[]),expected=roster.expected.filter(entry=>!omit.has(entry.name)),
  actual=row.remaining.map(name=>{const entry=expected.find(item=>item.name===name)??{name,kind:"file",device:"1",inode:"99",mode:33152,size:"1"};const split="split" in row&&row.split===name?{...entry,device:"2"}:entry;return "alter" in row&&row.alter===name?{...split,inode:"999"}:split;});
 using db=new Database(":memory:");
 db.run("create table wanted (name text primary key, kind text, device text, inode text, mode integer, size text, step integer)");db.run("create table seen (name text primary key, kind text, device text, inode text, mode integer, size text)");
 for(const entry of expected)db.query("insert into wanted values (?,?,?,?,?,?,?)").run(entry.name,entry.kind,entry.device,entry.inode,entry.mode,entry.size,roster.order.indexOf(entry.name));
 for(const entry of actual)db.query("insert into seen values (?,?,?,?,?,?)").run(entry.name,entry.kind,entry.device,entry.inode,entry.mode,entry.size);
 const oracle=db.query("select case when exists(select 1 from seen s left join wanted w using(name) where w.name is null or s.kind!=w.kind or s.device!=w.device or s.inode!=w.inode or s.mode!=w.mode or s.size!=w.size) or exists(select 1 from wanted a join wanted b on a.step<b.step join seen sa on sa.name=a.name left join seen sb on sb.name=b.name where sb.name is null) then 'refuse' else coalesce((select name from wanted where name in (select name from seen) order by step limit 1),'done') end verdict").get() as {verdict:string};
 const verdict=classifyPersistentFundedRetirementRosterV1(expected as never,actual as never);
 expect(verdict).toBe(oracle.verdict);expect(verdict).toBe(row.next===null?"done":row.next);
});

test("detached roster recognizes every interrupted unlink boundary including the custody record",()=>{
 const root=scratch(),directory=join(root,"child");
 try{
  populate(directory,["fixed.dmg","image.json","substrate-birth.json","custody.json"]);
  const expected=capturePersistentFundedRetirementRosterV1(directory);expect(expected.map(row=>row.name).sort()).toEqual([...roster.order].sort());
  for(const name of roster.order){expect(classifyPersistentFundedRetirementRosterV1(expected,capturePersistentFundedRetirementRosterV1(directory))).toBe(name);const target=name?join(directory,name):directory;if(name==="m"||name==="")rmdirSync(target);else unlinkSync(target);}
  expect(classifyPersistentFundedRetirementRosterV1(expected,[])).toBe("done");
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("detached roster capture keeps the custody record optional and refuses foreign or linked lookalikes",()=>{
 const root=scratch(),directory=join(root,"child");
 try{
  populate(directory,["fixed.dmg","image.json"]);
  expect(capturePersistentFundedRetirementRosterV1(directory).map(row=>row.name)).not.toContain("custody.json");
  writeFileSync(join(directory,"custody.json.bak"),"x");expect(()=>capturePersistentFundedRetirementRosterV1(directory)).toThrow("Unknown funded capsule entry");rmSync(join(directory,"custody.json.bak"));
  symlinkSync(join(root,"absent"),join(directory,"custody.json"));expect(()=>capturePersistentFundedRetirementRosterV1(directory)).toThrow();rmSync(join(directory,"custody.json"));
  writeFileSync(join(directory,"custody.json"),"{}");expect(capturePersistentFundedRetirementRosterV1(directory).map(row=>row.name)).toContain("custody.json");
  expect(()=>requirePersistentFundedRetirementProjectedPathsV1(directory,["custody.json"])).not.toThrow();
 }finally{rmSync(root,{recursive:true,force:true});}
});

const maximumPathCharacters=256;
test.each(paths)("projected quarantine path: $name / $delta",row=>{
 const suffix=schema.definitions.Protocol.const.quarantineSuffix,base=process.cwd(),length=maximumPathCharacters-suffix.length-1-row.name.length+row.delta,directory=join(base,"x".repeat(length-base.length-1));
 expect(join(directory+suffix,row.name).length).toBe(maximumPathCharacters+row.delta);
 if(row.accepted)expect(()=>requirePersistentFundedRetirementProjectedPathsV1(directory,[row.name])).not.toThrow();else expect(()=>requirePersistentFundedRetirementProjectedPathsV1(directory,[row.name])).toThrow();
});
