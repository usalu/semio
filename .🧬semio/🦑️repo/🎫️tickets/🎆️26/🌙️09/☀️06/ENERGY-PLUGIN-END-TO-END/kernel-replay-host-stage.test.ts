import {test,expect} from "bun:test";
import {build} from "./kernel-replay-host-stage";
test("replay ownership changes only its import environment and mount",async()=>{
 const m=build();const file=(tail:string)=>[...m].find(([p])=>p.endsWith(tail))![1];
 const replay=file("📬️kernel-replay-client/🦀️.rs"),before=replay.before.split("#[path = \"🔁️spawn-recovery/🦀️.rs\"]")[1],after=replay.after.split("#[path = \"🔁️spawn-recovery/🦀️.rs\"]")[1]; expect(after).toBe(before);
 expect(file("📡️kernel-protocol/🦀️.rs").after).toContain("pub use semio_renderer_wgpu_host_plumbing::replay_vocabulary::*;"); expect(file("🔧️host-plumbing/🦀️.rs").after).toContain("pub mod replay_vocabulary;");
 const lock=m.get("Cargo.lock")!;const split=(s:string)=>{const a=s.indexOf("name = \"semio-renderer-wgpu-host-plumbing\""),b=s.indexOf("\n[[package]]",a);return [s.slice(0,a),s.slice(a,b),s.slice(b)]};const x=split(lock.before),y=split(lock.after);expect(y[0]).toBe(x[0]);expect(y[2]).toBe(x[2]);for(const dep of ["semio-framework","semio-framework-async-slots","semio-os-kernel","semio-ui-contract"])expect(y[1]).toContain(` \"${dep}\",`);
 for(const [path,v] of m)if(path.endsWith("Cargo.toml"))expect(()=>Bun.TOML.parse(v.after)).not.toThrow();
 const Parser=(await import("web-tree-sitter")).default;await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm").replace(/^file:\/\//,"")));for(const [path,v] of m)if(path.endsWith(".rs")){const tree=parser.parse(v.after);expect(tree.rootNode.hasError()).toBe(false);tree.delete()}parser.delete();
});
