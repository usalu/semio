import {test,expect} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {parse} from "@iarna/toml";
import fixture from "./🔣️.json" with {type:"json"};
import {componentSnapshotPlanV1} from "../🟦️.ts";
import {componentPassPlanV1} from "../../../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🟦️.ts";
import {requirePreparedComponentCutPlanV1} from "../✅️held/🟦️.ts";

test("a fabricated cut proof cannot select a component plan",()=>{
 expect(()=>requirePreparedComponentCutPlanV1({},{} as never,{} as never,new Set([fixture.selected]))).toThrow("Live prepared component cut required");
});

test("component selection comes from the frozen source and maps to the origin",()=>{
 const base=resolve(process.env.SEMIO_TEST_ARTIFACT_DIR??".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GIS-PLUGIN-END-TO-END/🗑️generated");mkdirSync(base,{recursive:true});const box=mkdtempSync(join(base,"cut-plan-")),live=join(box,"live"),cut=join(box,"cut"),policy="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json";
 try{for(const root of[live,cut]){mkdirSync(join(root,"guest"),{recursive:true});mkdirSync(join(root,policy,".."),{recursive:true});writeFileSync(join(root,policy),JSON.stringify({generatedDirectories:[]}));writeFileSync(join(root,"Cargo.toml"),fixture.workspace);}writeFileSync(join(live,"guest/Cargo.toml"),fixture.after);writeFileSync(join(cut,"guest/Cargo.toml"),fixture.after);
 for(const mode of ["prototype","release"] as const)expect(componentSnapshotPlanV1(live,cut,new Set([fixture.selected]),mode)).toEqual(componentPassPlanV1(live,new Set([fixture.selected]),mode));writeFileSync(join(live,"guest/Cargo.toml"),fixture.before);
 const independently=parse(fixture.after) as any;const plan=componentSnapshotPlanV1(live,cut,new Set([fixture.selected]),"prototype");expect(independently.package.metadata.component.package).toBe("semio:"+fixture.selected);expect(plan.passes).toHaveLength(1);expect(plan.passes[0]!.manifest).toBe(join(live,"Cargo.toml"));expect(plan.passes[0]!.packages).toEqual([{name:independently.package.name,manifest:join(live,"guest/Cargo.toml")}]);expect(()=>componentSnapshotPlanV1(live,cut,new Set(["old"]),"prototype")).toThrow();writeFileSync(join(cut,"guest/Cargo.toml"),fixture.after.replace("version=\"0.1.0\"","version=\"0.1.0\"\nworkspace=\"../../outside\""));expect(()=>componentSnapshotPlanV1(live,cut,new Set([fixture.selected]),"prototype")).toThrow(/source image/);
 }finally{rmSync(box,{recursive:true,force:true});}
});
