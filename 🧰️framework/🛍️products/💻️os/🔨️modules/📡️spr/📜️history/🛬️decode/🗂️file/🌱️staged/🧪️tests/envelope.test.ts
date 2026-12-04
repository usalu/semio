import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {resolve} from "node:path";
import fixture from "./envelope.json";
const root=process.cwd(),{effectiveCargoSourceBoundaryV1}=await import(resolve(root,"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts"));
test("history source allowance applies only to its compiler unit",async()=>{
 const policy=await Bun.file(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json")).json(),manifest=Bun.TOML.parse(await Bun.file(resolve(root,fixture.manifest)).text()) as any,boundary=manifest.package.metadata.semio["rust-source-boundary"],authored=policy.storage.sourceBoundary;
 const admissionSchema=await Bun.file(resolve(root,"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🧬️schema/🔣️.json")).json(),cachingSchema=await Bun.file(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🧬️schema/🔣️.json")).json();
 const ajv=new Ajv({strict:false});expect(ajv.compile(admissionSchema)(authored)).toBe(true);expect(ajv.compile(cachingSchema.properties.storage.properties.sourceBoundary)(authored)).toBe(true);
 const db=new Database(":memory:");try{const oracle=db.query("SELECT min(?1,CASE WHEN ?2=?3 AND ?4=?5 AND ?6=?7 AND ?8=?9 THEN ?10 ELSE ?11 END) AS cap");for(const row of [fixture,{...fixture,target:"other"},{...fixture,kind:"library"},{...fixture,kind:"binary"},{...fixture,packageName:"other"},{...fixture,manifest:"other/Cargo.toml"}]){const expected=oracle.get(boundary.maxSourceBytes,row.manifest,fixture.manifest,row.packageName,fixture.packageName,row.target,fixture.target,row.kind,fixture.kind,fixture.limit,authored.maxSourceBytes) as {cap:number};expect(effectiveCargoSourceBoundaryV1(authored,boundary,row).maxSourceBytes).toBe(expected.cap);}expect(boundary).toEqual({maxSourceBytes:fixture.limit,maxSourceFiles:fixture.files,maxActiveLines:fixture.lines});expect(fixture.measuredBytes).toBeLessThanOrEqual(fixture.limit);}finally{db.close();}
});

test("compiler store delivers the exact source policy to admission",async()=>{
 const ts=await import("typescript"),source=await Bun.file(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🟦️.ts")).text(),tree=ts.createSourceFile("compiler.ts",source,ts.ScriptTarget.Latest,true);let initializer:any;
 const visit=(node:any)=>{if(ts.isVariableDeclaration(node)&&node.name.getText(tree)==="store"&&node.initializer?.getText(tree).includes("sourceBoundary:"))initializer=node.initializer;ts.forEachChild(node,visit);};visit(tree);expect(initializer).toBeDefined();
 const full=(await Bun.file(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json")).json()).storage.sourceBoundary,{unitLimits,...strict}=full;
 const bindings={reservationControl:{},opened:{root:"/owned"},buildDirectory:"/owned/build",captureDirectory:"/owned/capture",storage:{},declaration:{sourceBoundary:strict},nativeEnvironment:{},home:"/owned/home",targetDirectory:"/owned/target",unitCacheRootV1:()=>"/owned/cache",wrapperEnvironment:()=>({}),temporary:"/owned/tmp",repositoryCargoArtifactSourceBoundaryV1:()=>full};
 const store=Function(...Object.keys(bindings),`return (${initializer.getText(tree)});`)(...Object.values(bindings));const selected=effectiveCargoSourceBoundaryV1(store.sourceBoundary,{maxSourceBytes:fixture.limit,maxSourceFiles:fixture.files,maxActiveLines:fixture.lines},fixture);
 const db=new Database(":memory:");try{expect(selected.maxSourceBytes).toEqual((db.query("SELECT min(?1,?2) AS cap").get(fixture.limit,fixture.limit) as {cap:number}).cap);expect(store.sourceBoundary.unitLimits).toEqual(unitLimits);expect(strict).not.toHaveProperty("unitLimits");}finally{db.close();}
});
