import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {caseCollisionFindingV1,caseRenamePlanV1,caseTwinV1,foldedIndexV1,foldPathV1,renameCaseV1} from "../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};

test("the shared fold vectors hold",()=>{
 for(const row of fixture.folds)expect(foldPathV1(row.a)===foldPathV1(row.b),row.note).toBe(row.same);
});

test("a path that differs from a live path only by case is a twin, the path itself and unrelated paths are not",()=>{
 const live=foldedIndexV1(["a/🏛️bestest-600FF/x.ts","a/other.ts","a/ä.ts"]);
 expect(caseTwinV1("a/🏛️bestest-600ff/x.ts",live)).toBe("a/🏛️bestest-600FF/x.ts");
 expect(caseTwinV1("a/🏛️bestest-600FF/x.ts",live)).toBeUndefined();
 expect(caseTwinV1("a/other2.ts",live)).toBeUndefined();
 expect(caseTwinV1("a/Ä.ts",live)).toBe("a/ä.ts");
 expect(foldPathV1("A/B")).toBe("a/b");
});

test("the finding is typed and carries both languages with the paths filled in",()=>{
 const finding=caseCollisionFindingV1("d/Foo.ts","d/foo.ts");
 expect(finding.kind).toBe("case-collision");
 expect(finding.en).toContain("d/Foo.ts");
 expect(finding.en).toContain("d/foo.ts");
 expect(finding.de).toContain("d/Foo.ts");
 expect(finding.de).toContain("Schreibweise");
});

test("the shared rename vectors plan the same steps",async()=>{
 for(const row of fixture.renames)expect(await caseRenamePlanV1(row.target,directory=>(row.tree as Readonly<Record<string,readonly string[]|undefined>>)[directory]??[]),row.name).toEqual(row.steps);
});

test("a directory held under another spelling is renamed in one step with everything below it",async()=>{
 const root=mkdtempSync(join(tmpdir(),"case-rename-"));
 try{
  mkdirSync(join(root,"a","FF","t"),{recursive:true});
  writeFileSync(join(root,"a","FF","x.ts"),"one");writeFileSync(join(root,"a","FF","t","y.ts"),"two");
  expect(await renameCaseV1(root,"a/ff/x.ts")).toEqual([{directory:"a",from:"FF",to:"ff"}]);
  expect(readdirSync(join(root,"a"))).toEqual(["ff"]);
  expect(readdirSync(join(root,"a","ff")).sort()).toEqual(["t","x.ts"]);
  expect(await renameCaseV1(root,"a/ff/x.ts")).toEqual([]);
  expect(await renameCaseV1(root,"a/gone/x.ts")).toEqual([]);
 }finally{rmSync(root,{recursive:true,force:true});}
});
