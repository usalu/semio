import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{mkdtempSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{collectorStoredOnlyV1,idleStoredOnlyV1,startImplementationV1}from"../🟦️.ts";
import cases from"./idle-collector.json" with{type:"json"};
import backgroundCases from"./background-collector.json" with{type:"json"};

test("background CAS collection uses only stored implementations",()=>{
 using db=new Database(":memory:");const oracle=db.query("SELECT ?1=1 AND ?2='cache' AND (?3='gc' OR (?3='cas' AND ?4='gc')) AS value");
 for(const row of backgroundCases){const words=row.argv[0]==="repo"?row.argv.slice(1):row.argv,actual=collectorStoredOnlyV1(row.argv,{SEMIO_CACHE_BACKGROUND:row.background?"1":undefined});expect(actual).toBe(row.storedOnly);expect(Boolean((oracle.get(Number(row.background),words[0]??"",words[1]??"",words[2]??"") as {value:number}).value)).toBe(row.storedOnly);}
});

test("only idle cache collection uses stored groups",()=>{
 using db=new Database(":memory:");
 const oracle=db.query("SELECT ?1='cache' AND ?2='gc' AND ?3>0 AS value");
 for(const row of cases){const words=row.argv[0]==="repo"?row.argv.slice(1):row.argv;expect(idleStoredOnlyV1(row.argv)).toBe(row.storedOnly);expect(Boolean((oracle.get(words[0]??"",words[1]??"",words.filter(word=>word==="--idle").length) as {value:number}).value)).toBe(row.storedOnly);}
});

test("a cold idle collector refuses without promotion",async()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-idle-door-")),before=process.exitCode;let promotions=0;
 try{for(const [argv,env] of [[ ["repo","cache","gc","--idle"],{} ],[["repo","cache","cas","gc"],{SEMIO_CACHE_BACKGROUND:"1"}]] as const){await startImplementationV1(root,argv,env,{promote:async()=>{promotions++;throw Error("collector promotion");}});expect(promotions).toBe(0);expect(process.exitCode).toBe(75);}}
 finally{process.exitCode=before??0;rmSync(root,{recursive:true,force:true});}
});
