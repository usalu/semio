import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{mkdtempSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{diagnosticStoredOnlyV1,startImplementationV1}from"../🟦️.ts";
import cases from"./scheduler-controls.json" with{type:"json"};

test("scheduler controls and non-force host stop use stored groups",()=>{
 const db=new Database(":memory:");
 try{
  const oracle=db.query(`SELECT ?1='sealed' AND (
   (?2='scheduler' AND ?3 IN ('status','prioritize','cancel')) OR
   (?2='service' AND ?3='host' AND ?4='stop' AND ?5=3 AND ?6=0)
  ) AS value`);
  for(const row of cases){
   const end=row.argv.indexOf("--");
   const before=end<0?row.argv:row.argv.slice(0,end);
   const positional=before.filter(word=>!word.startsWith("--"));
   const words=positional[0]==="repo"?positional.slice(1):positional;
   const otherFlags=row.argv.filter(word=>word.startsWith("--")&&!["--language=en","--language=de"].includes(word)).length;
   const expected=oracle.get(row.mode,words[0]??"",words[1]??"",words[2]??"",words.length,otherFlags) as {value:number};
   expect(diagnosticStoredOnlyV1(row.argv,row.mode as "sealed"|"promote"),row.argv.join(" ")).toBe(row.storedOnly);
   expect(Boolean(expected.value)).toBe(row.storedOnly);
  }
 }finally{db.close();}
});

test("cold resource control refuses without promoting",async()=>{
 const root=mkdtempSync(join(tmpdir(),"resource-control-")),before=process.exitCode;
 let promotions=0;
 try{
  for(const args of [["scheduler","status"],["scheduler","prioritize","nonce"],["scheduler","cancel","nonce"],["service","host","stop"]]){
   await startImplementationV1(root,["repo",...args],{SEMIO_REPO_SEAL:"sealed"},{promote:async()=>{promotions++;throw Error("unexpected promotion");}});
   expect(promotions).toBe(0);
   expect(process.exitCode).toBe(75);
  }
 }finally{process.exitCode=before??0;rmSync(root,{recursive:true,force:true});}
});
