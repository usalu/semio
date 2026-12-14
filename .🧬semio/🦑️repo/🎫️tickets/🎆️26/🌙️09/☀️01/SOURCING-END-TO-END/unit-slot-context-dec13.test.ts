import {createHash} from "node:crypto";
import {unitKeyV1,OUTPUT_DETERMINISM_V1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔏️key/🟦️.ts";
import cases from "./unit-slot-context-cases-dec13.json" with {type:"json"};
import {expect,test} from "bun:test";
import {slotMetadataV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/🪪️identity/🟦️.ts";
const input=(digest:string)=>({toolchain:"toolchain",normalized:["--crate-name=paged_list","--crate-type=lib","--emit=dep-info,metadata,link","--extern",`contract=#${digest}`],sourceSha256:"source",externs:[{name:"contract",sha256:digest}],environment:[] as [string,string][]});
test("linked units with distinct bound extern contexts need distinct compiler-visible slot identity",()=>{
 const a=slotMetadataV1(input("a".repeat(64)),[],["slot","same"]),b=slotMetadataV1(input("b".repeat(64)),[],["slot","same"]);
 expect(a).not.toBe(b);expect(a).toBe(slotMetadataV1(input("a".repeat(64)),[],["slot","same"]));
});

test("independent metadata vectors",()=>{for(const row of cases.cases)expect(slotMetadataV1(input(row.digest),[],["slot","same"])).toBe(row.metadata);});

test("new namespace does not admit old cache keys",()=>{const v=input("a".repeat(64));const legacy=createHash("sha256").update(JSON.stringify(["semio.cargo.unit-cache/v3",v.toolchain,v.normalized,v.sourceSha256,v.externs.map(row=>[row.name,row.sha256]),v.environment,["determinism",OUTPUT_DETERMINISM_V1.version]])).digest("hex");const current=createHash("sha256").update(JSON.stringify(["semio.cargo.unit-cache/v4",v.toolchain,v.normalized,v.sourceSha256,v.externs.map(row=>[row.name,row.sha256]),v.environment,["determinism",OUTPUT_DETERMINISM_V1.version]])).digest("hex");expect(unitKeyV1(v)).toBe(current);expect(current).not.toBe(legacy);});
