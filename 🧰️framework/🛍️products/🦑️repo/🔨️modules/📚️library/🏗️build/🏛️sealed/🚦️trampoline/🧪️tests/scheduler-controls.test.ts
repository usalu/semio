import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{mkdtempSync,rmSync}from"node:fs";
import{join}from"node:path";
import{diagnosticStoredOnlyV1,startImplementationV1}from"../🟦️.ts";
import cases from"./scheduler-controls.json" with{type:"json"};

test("scheduler controls use only stored groups",()=>{const db=new Database(":memory:");try{const oracle=db.query("SELECT ?1='sealed' AND ?2='scheduler' AND ?3 IN ('status','prioritize','cancel') AS value");for(const row of cases){const end=row.argv.indexOf("--"),prefix=(end<0?row.argv:row.argv.slice(0,end)).filter(word=>!word.startsWith("--")),words=prefix[0]==="repo"?prefix.slice(1):prefix,expected=Boolean((oracle.get(row.mode,words[0]??"",words[1]??"") as {value:number}).value);expect(diagnosticStoredOnlyV1(row.argv,row.mode as "sealed"|"promote")).toBe(row.storedOnly);expect(expected).toBe(row.storedOnly);}}finally{db.close();}});

test("cold scheduler control refuses without promoting",async()=>{const root=mkdtempSync(join(process.cwd(),".cache","scheduler-control-")),before=process.exitCode;let promotions=0;try{for(const verb of["status","prioritize","cancel"]){await startImplementationV1(root,["repo","scheduler",verb,"nonce"],{SEMIO_REPO_SEAL:"sealed"},{promote:async()=>{promotions++;throw Error("unexpected promotion");}});expect(promotions).toBe(0);expect(process.exitCode).toBe(75);}}finally{process.exitCode=before??0;rmSync(root,{recursive:true,force:true});}});
