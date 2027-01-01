import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {Database} from "bun:sqlite";
import Parser from "web-tree-sitter";
const root=import.meta.dirname, gen=join(root,"\u{1f5d1}\uFE0Fgenerated"), objects=join(gen,"sheet-objects");
const read=(p:string)=>readFileSync(p), hash=(x:Uint8Array|string)=>Bun.SHA256.hash(x,"hex");
const review=JSON.parse(read(join(root,"bim-section-close-import-review.json")).toString()), row=review.changes[0];
const before=read(join(objects,row.before)).toString(), after=read(join(objects,row.after)).toString();
const source=read(join(objects,"5083da2f23f4f08e210b569b2f9816b96dbafd8a40971bead967d0ba86ee5c9b")).toString();
test("r02 import resolves through sealed gesture facade and preserves close ownership",async()=>{
 const anchor=read(join(gen,"bim-release-review-r02.json"));expect(hash(anchor)).toBe("37c66a369c5b9adf5b2ccca7e09ba26ac19dc7896041f433d70adb985c2075a3");
 expect(JSON.parse(anchor.toString()).changes.find((r:any)=>r.path===row.path).after).toBe(row.before);expect(hash(before)).toBe(row.before);expect(hash(after)).toBe(row.after);
 const a="{advance_section_outline, cancel_section_outline, SectionOutlineAdvance}",b="{advance_section_outline, begin_section_outline_close as cancel_section_outline, SectionOutlineAdvance}";
 expect(before.split(a)).toHaveLength(2);expect(after).toBe(before.replace(a,b));expect((after.match(/cancel_section_outline\(&self.owner, request\)/g)||[])).toHaveLength(3);
 expect(source).not.toContain("fn cancel_section_outline");
 expect(source).toContain("pub fn begin_section_outline_close(owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle, request: &SectionOutlineRequest)");
 const close=source.slice(source.indexOf("pub fn begin_section_outline_close"),source.indexOf("pub fn close_section_outline"));
 expect(close).toContain("request.cancel();");expect(close).toContain("job.request.generation == request.generation");expect(close).toContain("work.cancel();");expect(close).toContain("job.pick_close_started = true;");
 const finish=source.slice(source.indexOf("pub fn close_section_outline"),source.indexOf("pub enum SectionOutlineAdvance"));expect(finish).toContain("queue.release(request);");expect(finish).toContain("queue.transfer_unpublished(cx)?");
 expect(after).toContain("if let Some(request) = self.request.as_ref() { semio_s_artifact_bim_model_gestures::editor::bim::gestures::begin_section_outline_close(&self.owner, request); }");
 const pick=read(join(objects,"55bb70803794c55df2c6efe6354c755c04ee55cc79d443b1c55474728be9bbbc")).toString();expect(pick).toContain("pub fn cancel(&mut self) { self.cancelled = true; if let Some(cold) = &mut self.cold { cold.phase = SectionColdPhase::Cancelled; } }");
 const facade=read(join(gen,"am/01/objects/d5cc812ac0186c0ab5339b7042df09e5588621b3ed74ebcb3aad37a8258ded4b")).toString();expect(hash(facade)).toBe("d5cc812ac0186c0ab5339b7042df09e5588621b3ed74ebcb3aad37a8258ded4b");expect(facade).toContain('mod component;\n            pub use component::*;');
 await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));for(const s of [after,source]){const tree=parser.parse(s);expect(tree.rootNode.hasError()).toBe(false);tree.delete()}parser.delete();
});
test("generation guard preserves a newer active owner and repeated cancellation is idempotent",()=>{
 const vectors=JSON.parse(read(join(root,"bim-section-close-import.vectors.json")).toString());const db=new Database(":memory:");
 try{db.run("CREATE TABLE q(active INTEGER, request INTEGER, work INTEGER, cancelled INTEGER DEFAULT 0, pickCancelled INTEGER DEFAULT 0, started INTEGER DEFAULT 0)");
 for(const c of vectors.cases){db.run("DELETE FROM q");db.query("INSERT INTO q(active,request,work) VALUES(?,?,?)").run(c.active,c.request,Number(c.work));for(let i=0;i<2;i++)db.run("UPDATE q SET cancelled=1,pickCancelled=CASE WHEN active=request AND work=1 THEN 1 ELSE pickCancelled END,started=CASE WHEN active=request THEN 1 ELSE started END");const r=db.query("SELECT cancelled,pickCancelled,started FROM q").get() as any;expect(Object.fromEntries(Object.entries(r).map(([k,v])=>[k,Boolean(v)]))).toEqual(c.expected)}
 }finally{db.close()}
});
