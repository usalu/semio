import {test,expect} from "bun:test";import {build} from "./host-test-split-stage";
test("six public executor laws move once with every assertion intact",async()=>{
 const map=build();const unit=[...map].find(([p])=>p.endsWith("executor/🧪️tests/🔬️unit/🦀️.rs"))![1];const integration=[...map].find(([p])=>p.endsWith("executor/🧪️tests/🔬️public/🦀️.rs"))![1];const manifest=[...map].find(([p])=>p.endsWith("🌐host/📦️packages/🦀️rust/Cargo.toml"))![1];
 const names=(s:string)=>[...s.matchAll(/async fn ([a-z0-9_]+)\(/g)].map(m=>m[1]);const original=names(unit.before), remaining=names(unit.after),moved=names(integration.after);
 expect(moved.length).toBe(6);expect([...moved,...remaining].sort()).toEqual([...original].sort());expect(new Set([...moved,...remaining]).size).toBe(original.length);
 const asserts=(s:string)=>[...s.matchAll(/assert(?:_eq|_ne)?!\([^;]+;/g)].map(m=>m[0]);const retained=unit.after.slice(unit.after.indexOf("#[semio_framework_async_macros::async_test]\nasync fn spawn_with_id"),unit.after.indexOf("#[semio_framework_async_macros::async_test]\nasync fn detach_and_reuse_ten_times")); const removed=asserts(unit.before).filter(a=>!asserts(retained).includes(a)); expect(asserts(integration.after)).toEqual(removed.slice(0,asserts(integration.after).length));
 expect(integration.after).not.toContain("LOCAL_EXECUTOR_TASK_SLOTS");expect(integration.after).toContain("let Ok(next) = executor.spawn(async move {}) else { break };");
 const toml=Bun.TOML.parse(manifest.after) as any;expect(toml.test.some((t:any)=>t.name==="cold-future-public")).toBe(true);
 const Parser=(await import("web-tree-sitter")).default;await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm").replace(/^file:\/\//,"")));for(const f of [unit,integration]){const tree=parser.parse(f.after);expect(tree.rootNode.hasError()).toBe(false);tree.delete()}parser.delete();
});
