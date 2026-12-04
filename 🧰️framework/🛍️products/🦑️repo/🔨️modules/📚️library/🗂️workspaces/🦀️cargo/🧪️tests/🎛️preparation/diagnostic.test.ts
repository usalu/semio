import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./🧫️diagnostic.json" with {type:"json"};
import causes from "./🧫️diagnostic-causes.json" with {type:"json"};
import {preparationDiagnosticV1} from "../../🩺️diagnostic/🟦️.ts";

test("bounded preparation diagnostics retain the nested Cargo cause",()=>{
 const text=(fixture.prefix+"\n").repeat(500)+fixture.cause+"\n"+fixture.detail+"\n"+(fixture.prefix+"\n").repeat(500)+fixture.suffix,db=new Database(":memory:");
 try{const actual=preparationDiagnosticV1(text),oracle=db.query("select instr(?1,?2)>0 cause,instr(?1,?3)>0 detail,instr(?1,?4)>0 terminal").get(actual,fixture.cause,fixture.detail,fixture.suffix) as object;expect(oracle).toEqual({cause:1,detail:1,terminal:1});expect(actual.length).toBeLessThanOrEqual(4096);}finally{db.close();}
});

test.each(causes)("colored preparation failure publishes its cause before setup ($diagnostic)",({diagnostic,terminal})=>{
 const setup=(fixture.prefix+"\n").repeat(500),wire=setup+"\u001b[31m"+diagnostic+"\u001b[0m\n"+fixture.detail+"\n"+setup+terminal,db=new Database(":memory:");
 try{
  const actual=preparationDiagnosticV1(wire),oracle=db.query("select instr(?1,?2)=1 head, instr(?1,?3)>0 detail, instr(?1,?4)>0 terminal, instr(?1,char(27))=0 plain").get(actual,diagnostic,fixture.detail,terminal);
  expect(oracle).toEqual({head:1,detail:1,terminal:1,plain:1});
  expect(actual.length).toBeLessThanOrEqual(4096);
 }finally{db.close();}
});
