/** 🧳️ Contract: the shard dismantle of a partition carries the paths its retirement keeps out of the shards before it retires them (no live shard under a carried path stalls the pass for ever), passes no protected paths, and rethrows every refusal of its exclusive turn that is not a lease timeout instead of reporting it as busy. */
import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import ts from "typescript";

const tree=ts.createSourceFile("maintenance.ts",readFileSync(new URL("../../🧰️maintenance/🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true);
const body=tree.statements.filter(row=>ts.isFunctionDeclaration(row)&&row.name?.text==="dismantleRepositoryPartitionShardsIfQuiescentV1").map(row=>row.getText(tree))[0]!;
test("the carry runs before the shards are retired and no protected path stalls the pass",()=>{
 expect(body).toBeDefined();
 expect(body.indexOf("carryBeforeRetirementV1(")).toBeGreaterThan(0);
 expect(body.indexOf("carryBeforeRetirementV1(")).toBeLessThan(body.indexOf("dismantleNativeImageShardsV1("));
 expect(body).not.toContain("protectedPaths");
});
test("only a lease timeout is busy, every other refusal of the exclusive turn is rethrown",()=>{
 const caught=body.slice(body.indexOf("catch(error)"));
 expect(caught).toContain("timed out");
 expect(caught.indexOf("throw error")).toBeLessThan(caught.indexOf('status:"busy"'));
});
