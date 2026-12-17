import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{mkdtempSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{idleStoredOnlyV1,startImplementationV1}from"../🟦️.ts";
import cases from"./idle-collector.json" with{type:"json"};

test("only idle cache collection uses stored groups",()=>{
 using db=new Database(":memory:");
 const oracle=db.query("SELECT ?1='cache' AND ?2='gc' AND ?3>0 AS value");
 for(const row of cases){const words=row.argv[0]==="repo"?row.argv.slice(1):row.argv;expect(idleStoredOnlyV1(row.argv)).toBe(row.storedOnly);expect(Boolean((oracle.get(words[0]??"",words[1]??"",words.filter(word=>word==="--idle").length) as {value:number}).value)).toBe(row.storedOnly);}
});

test("a cold idle collector refuses without promotion",async()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-idle-door-")),before=process.exitCode;let promotions=0;
 try{await startImplementationV1(root,["repo","cache","gc","--idle"],{}, {promote:async()=>{promotions++;throw Error("idle promotion");}});expect(promotions).toBe(0);expect(process.exitCode).toBe(75);}
 finally{process.exitCode=before??0;rmSync(root,{recursive:true,force:true});}
});
