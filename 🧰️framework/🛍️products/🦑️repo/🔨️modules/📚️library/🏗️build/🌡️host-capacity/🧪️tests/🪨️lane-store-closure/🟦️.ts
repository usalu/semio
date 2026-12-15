import {expect,test} from "bun:test";
import {join,relative,resolve} from "node:path";
import {importClosureV1} from "../../../../../../../🦑️repo/🔨️modules/🤝️shared-worktree/🛡️resilience/🧱️attestation-support/🟦️.ts";

const root=resolve(import.meta.dir,"../../../../../../../.."),forbidden=["🏗️build/📸️snapshot/🟦️.ts","🔬️test-file/","🔬️typecheck/","🧪️vitest/"];

/** 🪨️ The disk recovery of a host reaches the snapshot lanes only through the lane store leaf (`📸️snapshot/🪨️lane-store`): its import closure holds neither the snapshot capture (`📸️snapshot/🟦️.ts`) nor the test-file, typecheck or vitest code that a worker checkout must not load to free its disk. */
test("the real disk recovery never reaches the snapshot capture, the test-file runner, the typecheck or vitest",async()=>{
 const start=relative(root,join(import.meta.dir,"..","..","🧹️disk-recovery","🔌️real","🟦️.ts")).split("\\").join("/");
 const closure=await importClosureV1(root,[start]);
 expect(closure.length).toBeGreaterThan(0);
 expect(closure.some(path=>path.endsWith("📸️snapshot/🪨️lane-store/🟦️.ts"))).toBe(true);
 expect(closure.filter(path=>forbidden.some(word=>path.includes(word)))).toEqual([]);
});
