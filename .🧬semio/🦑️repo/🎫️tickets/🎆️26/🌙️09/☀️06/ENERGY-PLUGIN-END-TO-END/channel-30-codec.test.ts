import {test,expect} from "bun:test";import {build} from "./channel-30-codec-stage";
test("v30 typed codec source has checked authority and retained ownership",async()=>{
 const map=build();expect(map.size).toBe(7);const get=(end:string)=>[...map].find(([p])=>p.endsWith(end))![1].after;
 const typed=get("📨️app-command/🦀️.rs");expect(typed).toContain("window_id: Option<String>");expect(typed).toContain("window_config_generation: Option<u64>");
 const direct=get("📥️command-decoder/🦀️.rs");expect(direct).toContain("1 if window_id.is_some()");const enc=get("📤️command-encoder/🦀️.rs");expect(enc).toContain("window_config_generation.is_some() && window_id.is_none()");
 const original=get("🎟️original/🦀️.rs");expect(original).toContain("WindowOrdinal");expect(original).toContain("self.window_selection==Some(1)");const buildOwner=get("🎟️original/🏗️.rs");expect(buildOwner).toContain("self.texts[3].take().filter");
 const owner=get("🧾️command-owner/🦀️.rs");expect(owner).toContain("checkpoint_id.take().map(String::into_bytes).unwrap_or_default()");expect(owner).toContain("(3, AppCommand::SubmitMediaExport { window_id");
 const paged=get("🧭️command-cursor/🦀️.rs");expect(paged).toContain("MediaExportSubmitWindowGeneration");expect(paged).toContain("plugin.command-window-generation");
 const Parser=(await import("web-tree-sitter")).default;await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm").replace(/^file:\/\//,"")));for(const [,f]of map){const tree=parser.parse(f.after);expect(tree.rootNode.hasError()).toBe(false);tree.delete()}parser.delete();
});

test("typed preparation passes both optional fields from the retained command",async()=>{
 const {buildPreparation}=await import("./channel-30-preparation-stage");
 const map=buildPreparation();expect(map.size).toBe(2);
 const custody=[...map].find(([p])=>p.includes("🛂️manifest"))![1].after;
 const exchange=[...map].find(([p])=>p.includes("🔀️plugin-exchange"))![1].after;
 expect(custody).toContain("window_id.as_deref(),*window_config_generation,&mut self.media_submission");
 expect(exchange).toContain("variant,window,generation,receiver,cx");
 const Parser=(await import("web-tree-sitter")).default;await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm").replace(/^file:\/\//,"")));for(const [,f]of map){const tree=parser.parse(f.after);expect(tree.rootNode.hasError()).toBe(false);tree.delete()}parser.delete();
});
