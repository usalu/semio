import {test,expect} from "bun:test";import Ajv from "ajv";import {Database} from "bun:sqlite";
import fixture from "./output-frequency-reference.fixture.json";import schema from "./output-frequency-reference.schema.json";
test("three-part identity, exact removal, rank and collision rollback",()=>{
 expect(new Ajv().validate(schema,fixture)).toBe(true);
 const db=new Database(":memory:");db.exec("create table output(rank integer primary key, name text not null, key text not null, frequency text not null, unique(name,key,frequency))");
 const insert=db.query("insert into output values(?,?,?,?)");
 fixture.base.forEach((v,i)=>insert.run(i,v.name,v.key,v.frequency));insert.run(2,fixture.add.name,fixture.add.key,fixture.add.frequency);
 expect(()=>insert.run(3,fixture.duplicate.name,fixture.duplicate.key,fixture.duplicate.frequency)).toThrow();
 const before=db.query("select * from output order by rank").all();
 const rm=db.query("delete from output where name=? and key=? and frequency=?").run(fixture.remove.name,fixture.remove.key,fixture.remove.frequency);expect(rm.changes).toBe(1);
 expect((db.query("select frequency from output order by rank").all() as any[]).map(x=>x.frequency)).toEqual(fixture.retained);
 insert.run(0,fixture.remove.name,fixture.remove.key,fixture.remove.frequency);expect(db.query("select * from output order by rank").all()).toEqual(before);
 expect(()=>db.transaction(()=>{db.query("delete from output where rank=0").run();insert.run(0,fixture.add.name,fixture.add.key,fixture.add.frequency);})()).toThrow();
 expect(db.query("select * from output order by rank").all()).toEqual(before);db.close();
});

test("pinned patch, wire schema and source grammar",async()=>{
 const {build}=await import("./output-frequency-reference-stage");const staged=build();
 const {applyPatch,parsePatch}=await import("diff");
 const patch=await Bun.file(new URL("./🗑️generated/output-frequency-reference/changes.patch",import.meta.url)).text();
 const sections=parsePatch(patch);expect(sections.length).toBe(staged.size);
 for(const section of sections){const file=staged.get(section.oldFileName!);expect(file).toBeDefined();expect(applyPatch(file!.before,section,{fuzzFactor:0})).toBe(file!.after);}
 const find=(suffix:string)=>[...staged].find(([p])=>p.endsWith(suffix))![1].after;
 const add=JSON.parse(find("📊️add-output-variable/🧬️schema/🔣️.json")),remove=JSON.parse(find("📉️remove-output-variable/🧬️schema/🔣️.json"));
 expect(add["x-semio-energy-operation"].identity).toEqual(["name","key","reporting_frequency"]);
 expect(remove["x-semio-energy-operation"].identity).toEqual(["name","key","reporting_frequency"]);
 const validate=new Ajv({strict:false}).compile(remove);
 expect(validate({mutation:"removeOutputVariable",name:"Temperature",key:"Zone",reportingFrequency:"Daily"})).toBe(true);
 expect(validate({mutation:"removeOutputVariable",name:"Temperature",key:"Zone"})).toBe(false);
 const Parser=(await import("web-tree-sitter")).default;await Parser.init();const parser=new Parser();
 parser.setLanguage(await Parser.Language.load(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm").replace(/^file:\/\//,"")));
 for(const [path,file] of staged)if(path.endsWith(".rs")){const tree=parser.parse(file.after);expect(tree.rootNode.hasError()).toBe(false);tree.delete()}parser.delete();
 const ts=await import("typescript");
 for(const [path,file] of staged)if(path.endsWith(".ts")){const result=ts.transpileModule(file.after,{reportDiagnostics:true,compilerOptions:{target:ts.ScriptTarget.ESNext}});expect(result.diagnostics?.filter(d=>d.category===ts.DiagnosticCategory.Error)??[]).toEqual([]);}
});
