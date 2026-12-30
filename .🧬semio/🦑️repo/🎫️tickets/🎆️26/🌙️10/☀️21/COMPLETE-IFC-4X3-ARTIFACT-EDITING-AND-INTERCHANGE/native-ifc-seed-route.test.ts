import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import cases from "./native-ifc-seed-route-cases.json";
const root=process.cwd()+"/";
const renderer=root+"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/";
const ifc=root+"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/";
const {spaceArtifactCreationRequestFromAction}=await import(renderer+"🧱️elements/🏛️ShellHost/🧾️space-artifact-creation/🟦️.ts");
const {parseIfc4x3Step}=await import(ifc+"🚪️io/step.ts");
const fixture=JSON.parse(readFileSync(renderer+"🧱️elements/🏛️ShellHost/🧪️tests/🧫️fixtures/🌱️artifact-creation/🪪️catalog-authority/🔣️.json","utf8"));

test("real creation router rejects demo and payload overposts",()=>{
 const base={runtimeKey:fixture.catalog.runtimeKey,clientInstanceId:fixture.catalog.clientInstanceId,spaceId:fixture.catalog.spaceId,catalogGenerationId:fixture.catalog.catalogGenerationId,kindChoices:[fixture.catalog.member]};
 const db=new Database(":memory:");const q=db.query(`SELECT (SELECT count(*) FROM json_each(?1))=2 AND json_type(?1,'$.name')='text' AND json_type(?1,'$.kindChoice')='text' AND json_extract(?1,'$.kindChoice')=json_extract(?2,'$.kindChoices[0]') AND json_extract(?2,'$.runtimeKey')=json_extract(?3,'$.runtimeKey') AND json_extract(?2,'$.clientInstanceId')=json_extract(?3,'$.clientInstanceId') AND json_extract(?2,'$.catalogGenerationId')=json_extract(?3,'$.catalogGenerationId') AND json_extract(?2,'$.spaceId')='space-a' AND json_extract(?3,'$.spaceId')='space-a' ok`);
 for(const row of cases){
  const args:Record<string,string>={kindChoice:fixture.catalog.member,name:"Demo"};let current:any={...base};
  switch(row.mutation){case "example":args.exampleId="demo";break;case "pack":args.pack="fabricated";break;case "document":args.documentId="forged";break;case "generation":current.catalogGenerationId="4".repeat(64);break;case "client":current.clientInstanceId="other";break;case "space":current.spaceId="space-b";break;case "withdrawn":current=null;break;case "kind":args.kindChoice=args.kindChoice!.replaceAll("fixture.neutral-host-fixture.counter","fixture.other-owner.counter");break;}
  const result=spaceArtifactCreationRequestFromAction("os.create-space-artifact",args,"space-a","fixture-request",base,current);
  expect(result!==null,row.id).toBe(row.accepted);
  if(current!==null)expect(Boolean((q.get(JSON.stringify(args),JSON.stringify(base),JSON.stringify(current)) as {ok:number}).ok),row.id).toBe(row.accepted);
  if(result){expect(Object.keys(result).sort()).toEqual(["expectedCatalogGenerationId","kind","kindId","name","requestId","spaceId"]);}
 }db.close();
});

test("actual source seed is blank while the separate demo contains the wall",async()=>{
 const blank=readFileSync(ifc+"✏️editor/blank.ifc","utf8"),demo=readFileSync(ifc+"📚️examples/🎬️demo/🏗️.ifc","utf8");
 const [empty,example]=await Promise.all([parseIfc4x3Step(blank),parseIfc4x3Step(demo)]);
 expect(empty.entities.length).toBe(0);const walls=example.entities.filter((e:any)=>e.name==="IFCWALL");expect(walls.length).toBe(1);expect(walls[0].id).toBe(16n);expect(walls[0].args[0]).toEqual({kind:"string",value:"0BBBBBBBBBBBBBBBBBBBBB"});expect(walls[0].args[2]).toEqual({kind:"string",value:"Demo Wall"});
 const db=new Database(":memory:");db.run("CREATE TABLE lines(source TEXT,line TEXT)");const put=db.query("INSERT INTO lines VALUES (?,?)");for(const [id,text] of [["blank",blank],["demo",demo]] as const)for(const line of text.split(/\r?\n/u))put.run(id,line.trim());const count=db.query("SELECT count(*) n FROM lines WHERE source=? AND line LIKE '#%=IFCWALL(%'");expect((count.get("blank") as {n:number}).n).toBe(0);expect((count.get("demo") as {n:number}).n).toBe(1);db.close();
});

test("source routes genesis to reference birth and example to whole-document load",()=>{
 const editor=readFileSync(ifc+"✏️editor/🦀️.rs","utf8");
 expect(editor).toContain('include_bytes!("blank.ifc")');expect(editor).toContain("vec![crate::demo::source()]");
 const codec=readFileSync(root+"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/🧬️artifact-codec-table-and-replay/🦀️.rs","utf8");
 expect(codec).toContain("let birth=A::reference_birth()");expect(codec).toContain("artifact_app_genesis_pair::<A>(document_id)");
 const editorApp=readFileSync(root+"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/🖊️editor-app/🦀️.rs","utf8");expect(editorApp).toContain("{E::reference_birth()}");
 const materialize=readFileSync(root+"🌎️hub/🗿️artifact-authority/🌱️creation/🦀️.rs","utf8");expect(materialize).toContain("codec.initial_pair(&request.scope.document_id, &dialect, context)");
 const hub=readFileSync(root+"🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/🔗️native-codec/🦀️.rs","utf8");expect(hub).toContain("self.guest.genesis(document_id, context)");
 const actions=readFileSync(root+"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧷️command-routes/📥️staging/🧊️reserved-routes/🦀️.rs","utf8");expect(actions).toContain("Effect::LoadDocument { pack, spr }");
});
