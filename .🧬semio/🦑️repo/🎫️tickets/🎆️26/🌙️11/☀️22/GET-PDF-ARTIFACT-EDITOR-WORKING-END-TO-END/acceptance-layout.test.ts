import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {join, parse, sep} from "node:path";
import cases from "./acceptance-layout-cases.json" with {type:"json"};
import {acceptanceLayoutV1, acceptanceSuiteOutputV1} from "./acceptance-layout.mjs";

test("ticket output follows its owner while suite inputs remain in the execution ticket",()=>{
 const native=(path:string)=>join(parse(process.cwd()).root,...path.split("/").filter(Boolean));
 const db=new Database(":memory:");
 try{
  for(const row of cases){
   const output=native(row.output),layout=acceptanceLayoutV1(native(row.ticket));
   const oracle=db.query("select ?1 || ?2 || ?3 || ?2 || ?4 as path").get(output,sep,row.run,row.suite) as {path:string};
   expect(layout.input).toBe(native(row.ticket));
   expect(oracle.path).toBe(native(row.expected));
   expect(acceptanceSuiteOutputV1(output,row.run,row.suite)).toBe(oracle.path);
  }
  const layout=acceptanceLayoutV1(native(cases[0]!.ticket));
  expect(layout.output).toBe(native(cases[0]!.output));
  for(const bad of ["../escape","/absolute",".",""]) expect(()=>acceptanceSuiteOutputV1(layout.output,bad,"touch")).toThrow();
 }finally{db.close();}
});
