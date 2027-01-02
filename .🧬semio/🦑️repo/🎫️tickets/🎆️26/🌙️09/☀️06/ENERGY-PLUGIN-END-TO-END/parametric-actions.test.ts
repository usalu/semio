import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import schema from "./parametric-actions.schema.json";
import fixtures from "./parametric-actions.fixture.json";
import {build} from "./parametric-actions-stage";
test("normalized public actions have schema and independent numeric boundaries",()=>{
 const validate=new Ajv().compile(schema); const db=new Database(":memory:");
 for(const {action,args,valid} of fixtures){
  expect(validate({action,args})).toBe(valid);
  if("run" in args){const n=Number((args as {run:number|string}).run);const x=db.query("select typeof(?1) in ('integer','real') and ?1 between 0 and 4294967295 and ?1=cast(?1 as integer) as ok").get(n) as any;expect(Boolean(x.ok)).toBe(Number.isInteger(n)&&n>=0&&n<=4294967295)}
 }
 db.close();
});
test("combined pinned overlays parse and retain existing controls",async()=>{
 const staged=build();expect(staged.size).toBe(5);
 const c=[...staged].find(([p])=>p.endsWith("🎮️commands/🦀️.rs"))![1];
 const r=[...staged].find(([p])=>p.endsWith("📈️results/🦀️.rs"))![1];
 for(const id of ["start-parametric-runs","advance-parametric-run","cancel-parametric-runs","apply-parametric-variant","discard-parametric-runs"])expect(c.after).toContain(id);
 expect(c.after).toContain("Command::AdvanceParametricRun { resume: true }");
 expect(c.after).toContain("n.fract() == 0.0");
 for(const id of ["SET_VIEW_ACTION_ID","KEEP_RUN_ACTION_ID","DISCARD_RUNS_ACTION_ID","EXPORT_ACTION_ID"])expect(r.after).toContain(id);
 const Parser=(await import("web-tree-sitter")).default;await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm").replace(/^file:\/\//,"")));
 for(const [,file] of staged){const tree=parser.parse(file.after);expect(tree.rootNode.hasError()).toBe(false);tree.delete();}parser.delete();
});
