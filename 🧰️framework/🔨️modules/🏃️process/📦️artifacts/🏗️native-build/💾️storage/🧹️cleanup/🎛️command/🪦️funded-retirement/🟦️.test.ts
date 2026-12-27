import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtempSync,rmSync,symlinkSync,writeFileSync,mkdirSync,readFileSync,unlinkSync,rmdirSync} from "node:fs";
import {join} from "node:path";
import ts from "typescript";
import schema from "./🔣️schema.json" with {type:"json"};
import cases from "./🔣️cases.json" with {type:"json"};
import {capturePersistentFundedRetirementRosterV1,requirePersistentFundedRetirementProjectedPathsV1,classifyPersistentFundedRetirementRosterV1,requirePersistentFundedRetirementSettledV1} from "./🟦️.ts";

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

test("funded paths refuse projections beyond the workspace limit",()=>{
 const directory="/"+"x".repeat(239);
 expect(directory.length+schema.definitions.Protocol.const.recordSuffix.length).toBeGreaterThan(256);
 expect(()=>requirePersistentFundedRetirementProjectedPathsV1(directory,[])).toThrow("path exceeds limit");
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


test("funded publisher and replay check projected paths before effects",()=>{
 const source=ts.createSourceFile("command.ts",readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true);
 for(const [name,effect] of [["preparePersistentFundedRetirementV1","publishFundedRetirementIntentV1"],["continuePersistentFundedRetirementV1","renameSync"]]){
  const owner=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text===name);if(!owner)throw Error("Mounted funded owner missing");const body=owner.getText(source),gate=body.indexOf("requirePersistentFundedRetirementProjectedPathsV1(");expect(gate).toBeGreaterThan(-1);expect(gate).toBeLessThan(body.indexOf(effect));
 }
});
