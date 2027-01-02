import {test,expect} from "bun:test";
import {build} from "./parametric-tick-ingress-stage";
test("staged mounted public route covers spoofed arguments, state and control",async()=>{
 const map=build();expect(map.size).toBe(6);const law=[...map].find(([p])=>p.endsWith("🧵️mounted-dispatch-law/🦀️.rs"))![1];
 expect(law.after.startsWith(law.before)).toBe(true);
 for(const key of ["dispatch_fixture_action(","TICK_PARAMETRIC_RUN_ACTION_ID","energy.parametric.tick-internal","history_rows_and_mutations(&mut app).await","model_value(&app.snapshot().unwrap())","rename(&mut app"])expect(law.after.slice(law.before.length)).toContain(key);
 const Parser=(await import("web-tree-sitter")).default;await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm").replace(/^file:\/\//,"")));
 for(const [,file] of map){const tree=parser.parse(file.after);expect(tree.rootNode.hasError()).toBe(false);tree.delete();}parser.delete();
});
