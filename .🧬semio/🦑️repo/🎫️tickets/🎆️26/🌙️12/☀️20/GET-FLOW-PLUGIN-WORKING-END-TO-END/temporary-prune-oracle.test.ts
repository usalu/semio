import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtempSync,mkdirSync,writeFileSync,rmSync,rmdirSync,readdirSync,existsSync} from "node:fs";
import {join,dirname,resolve} from "node:path";
import fixture from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🗑️unit-hashes/🧪️tests/🧫️fixtures/temporary-prune.json" with {type:"json"};
test("only the removed file's ancestor is eligible after an interleaved empty attempt",()=>{
 const db=new Database(":memory:"),scratch=mkdtempSync(join(import.meta.dir,"🗑️generated","prune-fixture-"));
 try{
  const make=()=>{mkdirSync(join(scratch,fixture.oldAttempt),{recursive:true});writeFileSync(join(scratch,fixture.oldAttempt,fixture.staleFile),"x");};
  const prune=(directory:string)=>{for(const entry of readdirSync(directory,{withFileTypes:true}))if(entry.isDirectory())prune(join(directory,entry.name));if(directory!==scratch)try{rmdirSync(directory)}catch{}};
  make();rmSync(join(scratch,fixture.oldAttempt,fixture.staleFile));mkdirSync(join(scratch,fixture.newAttempt));prune(scratch);
  expect(existsSync(join(scratch,fixture.newAttempt))).toBe(false);
  make();rmSync(join(scratch,fixture.oldAttempt,fixture.staleFile));mkdirSync(join(scratch,fixture.newAttempt));
  const candidates=db.query("select value from json_each(?1) where value = ?2").all(JSON.stringify([fixture.oldAttempt,fixture.newAttempt]),fixture.oldAttempt) as {value:string}[];
  for(const candidate of candidates)rmdirSync(join(scratch,candidate.value));
  expect(!existsSync(join(scratch,fixture.oldAttempt))).toBe(fixture.oldPruned);
  expect(existsSync(join(scratch,fixture.newAttempt))).toBe(fixture.newSurvives);
 }finally{db.close();rmSync(scratch,{recursive:true,force:true})}
});
