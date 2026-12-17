import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {optionalModuleSpecifiersV1} from "../🟦️.ts";
import {nxBuildEngineClosureV1} from "../../../../🟨️.mjs";
import {guardedImports} from "./🔭️oracle/🟦️.ts";

const root=fileURLToPath(new URL("../../../../../../../../../",import.meta.url));
const cases=[
 `const a=await import("x").catch(()=>undefined);`,
 `await import("y").catch(error=>{throw error;});`,
 `await import("z").catch(error=>{if(error.code)throw error;return null;});`,
 `await import("w").catch(()=>import("v").catch(()=>{throw Error("v");}));`,
 "await import(`t`).catch(()=>null);import(\"x\").catch(()=>0);",
 `await import("u");await import("s").then(m=>m).catch(()=>null);`,
 "const s=`${import(\"q\").catch(()=>1)}`;",
 `await import /* c */ ("c").catch(()=>null);await import // c
("d").catch(()=>null);`,
 `import {a} from "e";try{a();}catch(error){throw error;}promise.catch(()=>null);`,
 "await \\u0069mport(\"f\").catch(()=>null);"
];

test("optional imports match the TypeScript oracle on hand-written cases",()=>{
 for(const source of cases)expect(Object.fromEntries(optionalModuleSpecifiersV1(source))).toEqual(Object.fromEntries(guardedImports(source)));
});

test("optional imports match the TypeScript oracle on every source of the build engine closure",()=>{
 const files=nxBuildEngineClosureV1().files.filter(file=>/\.[cm]?[jt]sx?$/u.test(file));
 expect(files.length).toBeGreaterThan(0);
 for(const file of files){const source=readFileSync(join(root,file),"utf8");expect([file,Object.fromEntries(optionalModuleSpecifiersV1(source))]).toEqual([file,Object.fromEntries(guardedImports(source))]);}
});
