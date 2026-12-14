import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import Ajv from"ajv";
import{readFileSync}from"node:fs";
import schema from"./native-presented-surface.schema.json";
import fixture from"./native-presented-surface.fixture.json";

test("presented-surface neutral cases and closed receipt match independent validators",()=>{
 const db=new Database(":memory:");
 try{
  for(const row of fixture.cases){
   const oracle=db.query<{accepted:number},[number,number,number]>("select (?1 and ?2 and ?3) accepted").get(Number(row.visible),Number(row.source),Number(row.identity))!;
   expect(Boolean(oracle.accepted),row.name).toBe(row.accepted);
  }
  for(const stream of fixture.streams){
   expect(new Ajv({strict:false}).validate({type:"object",additionalProperties:false,required:["name","frames","conflict","accepted"],properties:{name:{type:"string"},frames:{type:"integer",minimum:1025},conflict:{type:"boolean"},accepted:{type:"boolean"}}},stream)).toBe(true);
   const oracle=db.query<{accepted:number},[number,number]>("with recursive rows(n,identity) as (select 1, 'exact' union all select n+1,case when n=?1 and ?2 then 'foreign' else 'exact' end from rows where n<?1+?2) select count(distinct identity)=1 accepted from rows").get(stream.frames,Number(stream.conflict))!;
   expect(Boolean(oracle.accepted),stream.name).toBe(stream.accepted);
  }
  const row={stage:"presented",instance:7,generation:"9",frame:"4",platform:"macos",physical:123,document:"a".repeat(64),surface:"b".repeat(64),window:"c".repeat(64)};
  const validate=new Ajv({strict:false}).compile(schema);
  expect(validate(row)).toBe(true);
  expect(validate({...row,physicalWindow:"forged"})).toBe(false);
  expect(validate({...row,frame:"04"})).toBe(false);
  expect(validate({...row,physical:0})).toBe(false);
  expect(validate({...row,physical:4294967296})).toBe(false);
 }finally{db.close();}
});

test("presented receipt is produced after the accepted real scene and before runtime unlock",()=>{
 const root="../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/";
 const presenter=readFileSync(new URL(root+"🎯️targets/🧊️wgpu/🧊️renderer/🖥️frame-presentation/🎬️present-step-inner/🦀️.rs",import.meta.url),"utf8");
 const panels=readFileSync(new URL(root+"🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🪀️view-panels/🖱️pointer-input/🦀️.rs",import.meta.url),"utf8");
 const gpu=presenter.indexOf("self.gpu.prepared_present_step(packet, gpu_cursor)"),visible=presenter.indexOf("acknowledge_presented_input(input, input_candidate)",gpu),commit=presenter.indexOf("self.gate.acknowledge_presented(witness)",visible),trace=presenter.indexOf(".trace_presented_document_surface(cursor.frame.generation.0, number)",commit),unlock=presenter.indexOf("drop(runtime)",trace);
 expect(gpu).toBeGreaterThan(-1);expect(visible).toBeGreaterThan(gpu);expect(commit).toBeGreaterThan(visible);expect(trace).toBeGreaterThan(commit);expect(unlock).toBeGreaterThan(trace);
 expect(panels).toContain("presented_visible_document_matches(window, lease)");
 expect(panels).toContain("identity.document_id != channel.document_id");
});

test("Darwin observer checks the issued window before and after capture",()=>{const helper=readFileSync(new URL("./native-window-darwin.m",import.meta.url),"utf8");const before=helper.indexOf("selected.windowID != expectedWindowID"),capture=helper.indexOf("captureImageWithFilter",before),after=helper.indexOf("again.windowID != expectedWindowID",capture);expect(before).toBeGreaterThan(-1);expect(capture).toBeGreaterThan(before);expect(after).toBeGreaterThan(capture);});
