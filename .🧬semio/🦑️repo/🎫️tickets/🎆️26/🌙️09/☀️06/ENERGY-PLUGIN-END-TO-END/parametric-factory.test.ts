import {test,expect} from "bun:test";import Ajv from "ajv";import {Database} from "bun:sqlite";import f from "./parametric-factory.fixture.json";import schema from "./parametric-factory.schema.json";
test("window, checked fold, revision, request and checkpoint admission",()=>{expect(new Ajv({allowUnionTypes:true}).validate(schema,f)).toBe(true);const db=new Database(":memory:");
for(const c of f.cases){const row=db.query("select coalesce(?1=?2,0) and ?3='energy.results' and ?4=?5 and ?6 and ?7='requested' and not ?8 and ?9='initial' as accepted").get(c.window,c.snapshotWindow,c.kind,c.base,c.revision,c.checked?1:0,c.state,c.checkpoint?1:0,c.admission) as any;expect(Boolean(row.accepted)).toBe(c.accept);}db.close();});

test("pinned overlay retains normal factory and uses the actual window authority",async()=>{
 const {build}=await import("./parametric-factory-stage");const staged=build();const {parsePatch,applyPatch,createTwoFilesPatch}=await import("diff");
 const patch=[...staged].map(([path,file])=>createTwoFilesPatch(path,path,file.before,file.after,"","",{context:3})).join("");
 const sections=parsePatch(patch);expect(sections.length).toBe(3);
 for(const section of sections){const file=staged.get(section.oldFileName!);expect(file).toBeDefined();expect(applyPatch(file!.before,section,{fuzzFactor:0})).toBe(file!.after);}
 const factory=[...staged].find(([p])=>p.endsWith("🖥️editor-impl/🦀️.rs"))![1];
 const normal='        if request.tool_id != tools::simulation::TOOL_ID || request.purpose != ToolRunJobPurpose::Run {';
 expect(factory.after.slice(factory.after.indexOf(normal))).toBe(factory.before.slice(factory.before.indexOf(normal)));
 for(const required of ["request.window_id.filter","config.window_id() == window","config.get::<results_window::config::EnergyResultsWindowConfigOwner>()","journal::read_checked(&config.view.parametric_journal)","VariantTicket::from_queue(&queue, request.identity)","request.admission != semio_plugin::ToolRunJobAdmission::Initial","request.checkpoint.is_some()","EnergySimulationRunJob::for_document_variant"])expect(factory.after).toContain(required);
 const framework=await Bun.file("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🎚️config/📜️contract/📐️owner-contract-and-mutation/🦀️.rs").text();
 expect(framework).toContain("self.window_kind_id == O::WINDOW_KIND_ID");expect(framework).toContain("self.snapshot.get::<O::State>()");
 const ticket=await Bun.file("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️simulation-session/🧵️run-job/🎟️variant/🦀️.rs").text();
 expect(ticket).toContain("queue.base_revision() != identity.base_revision");expect(ticket).toContain("queue.requested() != Some(tag.entry as usize)");
 const Parser=(await import("web-tree-sitter")).default;await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm").replace(/^file:\/\//,"")));
 for(const [,file] of staged){const tree=parser.parse(file.after);expect(tree.rootNode.hasError()).toBe(false);tree.delete();}parser.delete();
});
