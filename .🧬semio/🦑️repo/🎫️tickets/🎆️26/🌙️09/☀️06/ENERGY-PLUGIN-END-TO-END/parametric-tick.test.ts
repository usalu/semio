import {test,expect} from "bun:test";
import {build} from "./parametric-tick-stage";
test("runtime tick is distinct and the public action branch refuses it",async()=>{
 const staged=build();const command=[...staged].find(([p])=>p.endsWith("🎮️commands/🦀️.rs"))![1].after;
 const ui=[...staged].find(([p])=>p.endsWith("📈️results/🦀️.rs"))![1].after;
 expect(command).toContain('Self::TickParametricRun => TICK_PARAMETRIC_RUN_ACTION_ID');
 expect(command).toContain('super::TICK_PARAMETRIC_RUN_ACTION_ID => return Err(super::refusal("energy.parametric.tick-internal"');
 expect(command).toContain("EnergyModelEditorCommand::TickParametricRun.encode_op()");
 expect(command).toContain("Command::AdvanceParametricRun { resume: true }");
 expect(ui).toContain("in_palette: false, ..action(editor_commands::TICK_PARAMETRIC_RUN_ACTION_ID");
 const Parser=(await import("web-tree-sitter")).default;await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm").replace(/^file:\/\//,"")));
 for(const [,file] of staged){const tree=parser.parse(file.after);expect(tree.rootNode.hasError()).toBe(false);tree.delete();}parser.delete();
});
