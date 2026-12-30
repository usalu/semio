import { expect,test } from "bun:test";
import { readFileSync } from "node:fs";
import cases from "./native-name-render-provenance-cases.json";
const base="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/";
const read=(p:string)=>readFileSync(base+p,"utf8");
test("current native owner handoffs retain no source selection carrier",()=>{
 const slots=read("⚛️reactor/🩹️patches/🎰️surface-slots-and-reconcile-grant/🦀️.rs");
 const slot=slots.slice(slots.indexOf("struct SurfaceSlot"),slots.indexOf("struct MountedTreeProducer"));
 expect(slot).toContain("acknowledged_revision");expect(slot).toContain("generation");
 expect(slot).not.toContain("canonical_base_revision");expect(slot).not.toContain("selection");
 expect(slots).toContain("commit_source(&mut self, source: &mut Option<ComponentTree>");
 const receiving=read("⚛️reactor/🔄️turn/📥️receiving/auxiliary.rs");
 const owner=receiving.slice(receiving.indexOf("struct StagedAuxiliaryInput"),receiving.indexOf("fn invalid()"));
 expect(owner).not.toContain("selection");expect(owner).not.toContain("canonical_base_revision");
 expect(receiving).toContain("app.receive_render_work_request(body,donor,view,cx)");
 const op=read("📜️declaration/👁️view/🪪️operation-contexts/🦀️.rs");
 expect(op).toContain("operation.canonical_base_revision[..8]");
});
test("neutral selection and source cases require every identity",()=>{
 for(const c of cases){const accept=c.prefix==="same"&&c.suffix==="same"&&c.selectionGeneration==="same"&&c.name==="same";expect(accept,c.id).toBe(c.transfer);}
});
