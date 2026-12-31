import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {existsSync,readdirSync,readFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {mkdir,mkdtemp,rm,rmdir,writeFile} from "node:fs/promises";
import fixture from "./🔣️.json";
import projectSchema from "../../../../../🏗️build/🧬️schema/📋️project/🔣️.json";
import {reactPlaygroundAncestorTargetsV1,reactPlaygroundGeneratedWorkV1,reactPlaygroundGeneratorTargetsV1,reactPlaygroundPendingProjectsV1,reactPlaygroundProjectTargetsV1,publicationPrerequisitePathsV1,publicationInputMissingV1} from "../🟦️.ts";
test("React scan selects only owned generators in the selected Cargo closure",()=>{using db=new Database(":memory:");let roots:readonly string[]=[];const targets=reactPlaygroundGeneratorTargetsV1(fixture.entries,new Set(fixture.selected),fixture.owners,fixture.support,fixture.contracts,selected=>{roots=selected;return{crates:selected.map(directory=>({directory})),unsupported:[]};});const expected=db.query("select json_extract(c.value,'$.target') target from json_each(?1) c where json_extract(c.value,'$.ownership')='owned' and json_type(c.value,'$.target')='text' and exists(select 1 from json_each(c.value,'$.nativeConsumers') n where n.value in (select r.value from json_each(?2) r))").all(JSON.stringify(fixture.contracts),JSON.stringify(fixture.expectedRoots)) as {target:string}[];expect(roots).toEqual(fixture.expectedRoots);expect([...targets]).toEqual(fixture.expectedTargets);expect(expected.map(row=>row.target)).toEqual(fixture.expectedTargets);});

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
  const present: readonly string[]=row.present;
  const actual=await reactPlaygroundPendingProjectsV1(records,async path=>present.includes(path));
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

test("publication sources are planned within the owner before catalog projection",()=>{
 const base=resolve("/workspace"),owner=join(base,"owner"),manifest=join(owner,"publication/manifest.json");
 const doc={schema:"semio.os.catalog-publication/v1",publications:[{id:"fixture",output:"catalog.json",source:"payload.json",payloadSchema:"schema.json",integrity:[]}]};
 const schema=JSON.parse(readFileSync(resolve(import.meta.dir,"../../../../../📇️catalog/📣️publication/🧬️schema/🔣️.json"),"utf8"));
 expect(new Ajv({strict:false}).compile(schema)(doc)).toBe(true);
 expect(publicationPrerequisitePathsV1(base,owner,manifest,doc)).toEqual([join(owner,"publication/payload.json"),join(owner,"publication/schema.json")]);
 expect(()=>publicationPrerequisitePathsV1(base,owner,manifest,{...doc,publications:[{...doc.publications[0],source:"../../outside"}]})).toThrow();
 const launch=readFileSync(new URL("../../../🎮️playground/🟦️.ts",import.meta.url),"utf8");
 const scan=launch.indexOf("await playgroundPublicationPrerequisitesV1"), prepare=launch.indexOf("await ensurePlaygroundGeneratedInputsV1(workspace, invocation, publicationPrerequisites)"), project=launch.indexOf("const projectCatalog =");
 expect(scan).toBeGreaterThan(0); expect(prepare).toBeGreaterThan(scan); expect(project).toBeGreaterThan(prepare);
});

test("missing publication inputs resolve one declared producer",async()=>{
 const workspace=resolve(import.meta.dir,...Array(10).fill("..")),generated=join(workspace,".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️10/☀️21/COMPLETE-IFC-4X3-ARTIFACT-EDITING-AND-INTERCHANGE/🗑️generated");
 await mkdir(generated,{recursive:true});const root=await mkdtemp(join(generated,"publication-"));
 try {
  const owner=join(root,"owner"),fixture=JSON.parse(readFileSync(new URL("./🧫️fixtures/project.json",import.meta.url),"utf8"));
  await mkdir(owner);await writeFile(join(owner,"📋️project.json"),JSON.stringify(fixture));
  const {generatedFileOwnersV1}=await import("../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🏭️generated-owner/🟦️.ts");
  const missing=[join(owner,"payload.json"),join(owner,"schema.json")];
  using db=new Database(":memory:");
  const expected=db.query("select distinct json_array('run',json_extract(?1,'$.name') || ':' || key) args from json_each(?1,'$.targets')").all(JSON.stringify(fixture)) as {args:string}[];
  expect(await generatedFileOwnersV1(root,missing)).toEqual(expected.map(row=>JSON.parse(row.args)));
 } finally {await rm(root,{recursive:true,force:true});await rmdir(generated).catch(()=>{});}
});

test("preflight admits manifests with publisher guards",async()=>{
 const {readOwnerPublicationManifestV1}=await import("../../../../../📇️catalog/📣️publication/🟦️.ts");
 const pkg={ownerRel:"owner",manifestPath:"owner/Cargo.toml"} as any;
 const text=new Map([["owner/Cargo.toml",'[package.metadata.semio.publications]\nmanifest = "publication.json"\n'],["owner/publication.json",'{"schema":"semio.os.catalog-publication/v1","publications":[]}']]);
 let symlink=false,override:Uint8Array|undefined;
 const view={kind:(path:string)=>path==="owner"?"directory":path==="owner/publication.json"&&symlink?"symlink":text.has(path)?"file":null,readBytes:(path:string)=>path==="owner/publication.json"&&override?override:new TextEncoder().encode(text.get(path)!),readText:(path:string)=>text.get(path)!,entries:()=>[]};
 expect(readOwnerPublicationManifestV1("/workspace",pkg,view)?.publications).toEqual([]);
 text.set("owner/publication.json",'{"schema":"semio.os.catalog-publication/v1","schema":"semio.os.catalog-publication/v1","publications":[]}');
 expect(()=>readOwnerPublicationManifestV1("/workspace",pkg,view)).toThrow("invalid JSON");
 symlink=true;expect(()=>readOwnerPublicationManifestV1("/workspace",pkg,view)).toThrow("no-follow");
 symlink=false;override=new Uint8Array([0xff]);expect(()=>readOwnerPublicationManifestV1("/workspace",pkg,view)).toThrow("invalid JSON");
 override=new Uint8Array(1024*1024+1);expect(()=>readOwnerPublicationManifestV1("/workspace",pkg,view)).toThrow("byte limit");
});

test("publication input planning rejects linked or non-directory ancestry",()=>{
 const files=new Map<string,"directory"|"file"|"symlink">([["owner","directory"],["owner/publication","directory"],["owner/publication/payload.json","file"]]);
 const kind=(path:string)=>files.get(path)??null;
 expect(publicationInputMissingV1("owner/publication/payload.json",kind)).toBe(false);
 files.delete("owner/publication/payload.json");expect(publicationInputMissingV1("owner/publication/payload.json",kind)).toBe(true);
 files.set("owner/publication","symlink");expect(()=>publicationInputMissingV1("owner/publication/payload.json",kind)).toThrow("no-follow");
});
