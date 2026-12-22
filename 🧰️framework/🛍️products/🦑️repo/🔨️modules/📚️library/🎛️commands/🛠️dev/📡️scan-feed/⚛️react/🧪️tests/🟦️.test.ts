import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {existsSync,readdirSync,readFileSync} from "node:fs";
import {join,resolve} from "node:path";
import fixture from "./🔣️.json";
import projectSchema from "../../../../../🏗️build/🧬️schema/📋️project/🔣️.json";
import {reactPlaygroundAncestorTargetsV1,reactPlaygroundGeneratedWorkV1,reactPlaygroundGeneratorTargetsV1,reactPlaygroundPendingProjectsV1,reactPlaygroundProjectTargetsV1} from "../🟦️.ts";
test("React scan selects only owned generators in the selected Cargo closure",()=>{using db=new Database(":memory:");let roots:readonly string[]=[];const targets=reactPlaygroundGeneratorTargetsV1(fixture.entries,new Set(fixture.selected),fixture.owners,fixture.support,fixture.contracts,selected=>{roots=selected;return{crates:selected.map(directory=>({directory})),unsupported:[]};});const expected=db.query("select json_extract(c.value,'$.target') target from json_each(?1) c where json_extract(c.value,'$.ownership')='owned' and exists(select 1 from json_each(c.value,'$.nativeConsumers') n where n.value in (select r.value from json_each(?2) r))").all(JSON.stringify(fixture.contracts),JSON.stringify(fixture.expectedRoots)) as {target:string}[];expect(roots).toEqual(fixture.expectedRoots);expect([...targets]).toEqual(fixture.expectedTargets);expect(expected.map(row=>row.target)).toEqual(fixture.expectedTargets);});

test("React scan admits only explicitly declared project generators",()=>{
 using db=new Database(":memory:");
 const validate=new Ajv({strict:true}).compile(projectSchema.properties.metadata.properties.semio.properties.playgroundGeneratedTargets);
 expect(validate(["claims"])).toBe(true);
 expect(validate(["claims","claims"])).toBe(false);
 const oracle=db.query("select json_array('run',json_extract(p.value,'$.name') || ':' || t.value) args from json_each(?1) p, json_each(p.value,'$.metadata.semio.playgroundGeneratedTargets') t order by args").all(JSON.stringify(fixture.projects)) as {args:string}[];
 expect(reactPlaygroundProjectTargetsV1(fixture.projects)).toEqual(fixture.expectedProjectArguments);
 expect(oracle.map(row=>JSON.parse(row.args))).toEqual(fixture.expectedProjectArguments);
 expect(()=>reactPlaygroundProjectTargetsV1([{name:"@fixture/s-dev",targets:{},metadata:{semio:{playgroundGeneratedTargets:["missing"]}}}])).toThrow();
 expect(()=>reactPlaygroundProjectTargetsV1([{name:"@fixture/s-dev",targets:{claims:{}},metadata:{semio:{playgroundGeneratedTargets:["claims"]}}}])).toThrow();
 expect(()=>reactPlaygroundProjectTargetsV1([{name:"@fixture/s-dev",targets:{},metadata:{semio:{playgroundGeneratedTargets:["../../other"]}}}])).toThrow();
});

test("every S variant entry receives the authored format generator",async()=>{
 const workspace=resolve(import.meta.dir,...Array(10).fill("..")),variants=join(workspace,"✏️s/🧑‍💻dev/🎭️variants"),expected=[["run","@semio-tech/s-dev-composition:generate-stdio-format-claims"]];
 const entries=readdirSync(variants,{withFileTypes:true}).filter(row=>row.isDirectory()).map(row=>join(variants,row.name,"🧬️schema/🔣️.json"));
 expect(entries.length).toBeGreaterThan(1);
 for(const path of entries){const contribution=JSON.parse(readFileSync(path,"utf8")) as {browserEntry:string};expect(await reactPlaygroundAncestorTargetsV1(workspace,contribution.browserEntry),path).toEqual(expected);}
});

test("warm guest still generates a missing owned browser output",async()=>{
 using db=new Database(":memory:");
 const records=[{request:fixture.expectedProjectArguments[0]!,outputs:["/workspace/s/generated.json"]}];
 for(const row of fixture.projectReadiness){
  const expected=db.query("select case when exists(select 1 from json_each(?1) where value=?2) then 0 else 1 end pending").get(JSON.stringify(row.present),records[0]!.outputs[0]) as {pending:number};
  const actual=await reactPlaygroundPendingProjectsV1(records,async path=>row.present.includes(path));
  expect(actual,row.id).toEqual(row.expected);
  expect(actual.length,row.id).toBe(expected.pending);
 }
});

test("the actual Shooting project plans only absent browser output",async()=>{
 const workspace=resolve(import.meta.dir,...Array(10).fill(".."));
 const entry="✏️s/🧑‍💻dev/🎭️variants/🎥️shooting/🚀️entry/🟦️.ts",request=["run","@semio-tech/s-dev-composition:generate-stdio-format-claims"];
 const output=join(workspace,"✏️s/🧑‍💻dev/🚀️entry/🧭️format-catalog/🤖️generated/stdio-format-claims.json");
 const rust=["run","@fixture/cargo:generate"],work=await reactPlaygroundGeneratedWorkV1(workspace,entry,[request,rust]);
 expect(work.immediate).toEqual(existsSync(output)?[]:[request]);
 expect(work.remaining).toEqual([rust]);
 await expect(reactPlaygroundGeneratedWorkV1(workspace,entry,[])).rejects.toThrow("Playground generator authority changed");
 const source=readFileSync(new URL("../../../🎮️playground/🟦️.ts",import.meta.url),"utf8");
 const selected=source.indexOf("const work = await reactPlaygroundGeneratedWorkV1"), launched=source.indexOf("await ensurePlaygroundGeneratedInputsV1(workspace, invocation, work.immediate)"), boot=source.indexOf('runPlaygroundStageV1(workspace, "boot-components"');
 expect(selected).toBeGreaterThan(0);expect(launched).toBeGreaterThan(selected);expect(boot).toBeGreaterThan(launched);
});
