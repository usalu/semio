import { expect, test } from "bun:test";
import Ajv from "ajv";
import { resolve } from "node:path";
import fixture from "./🔣️local-site.json";
import originalFixture from "./🔣️live-original.json";
import { localSiteCatalogRootV1 } from "../🌐️static-site/🧭️selection/🟦️.ts";
import { requireLiveLocalSiteOriginalV1 } from "../../../🔌️plugin/📇️registry/🎮️playground/🧭️session/👓️reading/🟦️.ts";

test("local site accepts only the selected release catalog without a hub", () => {
  const validate = new Ajv().compile({ type: "object", required: ["version", "products", "variant", "cases"], properties: { version: { const: 1 }, products: { type: "string" }, variant: { type: "string" }, cases: { type: "array", items: { type: "object", required: ["catalog", "mode", "renderer", "hub", "source", "accepted"], properties: { catalog: { type: ["string","null"] }, mode: { type: "string" }, renderer: { type: "string" }, hub: { type: ["string","null"] }, source: { enum: ["provided","native"] }, accepted: { type: "boolean" } }, additionalProperties: false } } }, additionalProperties: false });
  expect(validate(fixture)).toBe(true);
  for (const row of fixture.cases) {
    const operation = () => localSiteCatalogRootV1(fixture.products, fixture.variant, row.renderer, row.mode, row.catalog??undefined,row.hub??undefined,row.source as "provided"|"native");
    if (row.accepted) expect(operation()).toBe(resolve(row.catalog??fixture.cases[0]!.catalog!));
    else expect(operation).toThrow();
  }
});

test("the local session reader refuses a frozen Original or different source", () => {
  const workspace = resolve("live"), roots = { live: workspace, frozen: resolve("frozen") } as const;
  const schema = { type: "object", required: ["version", "cases"], properties: { version: { const: 1 }, cases: { type: "array", items: { type: "object", required: ["repository", "original", "source", "mode", "accepted"], properties: { repository: { enum: ["live", "frozen"] }, original: { enum: ["live", "frozen"] }, source: { enum: ["live", "frozen"] }, mode: { enum: ["release", "prototype"] }, accepted: { type: "boolean" } }, additionalProperties: false } } }, additionalProperties: false };
  expect(new Ajv().validate(schema, originalFixture)).toBe(true);
  for (const row of originalFixture.cases) {
    const root = (key: string) => roots[key as keyof typeof roots];
    const operation = () => requireLiveLocalSiteOriginalV1({ repositoryRoot: root(row.repository), originalRoot: root(row.original), sourceRoot: root(row.source), mode: row.mode }, workspace);
    if (row.accepted) expect(operation).not.toThrow(); else expect(operation).toThrow();
  }
});


test("native distribution refuses a detached collector and other site before opening storage",async()=>{
 const {findWorkspaceRoot,withScriptProcessEnvelope,createScriptProcessEnvelope}=await import("@semio-tech/process/routing");
 const {createNativeBuildCallerCapabilitiesV1}=await import("../../../../../🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🟦️.ts");
 const {LocalSiteBuildScript}=await import("../📜️script.ts");
 const workspace=findWorkspaceRoot(),variant=fixture.variant;
 const capabilities=createNativeBuildCallerCapabilitiesV1(workspace,["dev","browser-site",variant,"release"],"semio",{...process.env,SEMIO_BUILD_MODE:"release"});
 await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:distribution",maximumElapsedMilliseconds:10000},capabilities,Date.now()),async invocation=>{
  const build=new LocalSiteBuildScript(workspace,workspace,invocation);
  await expect(build.run([variant,"react","release"])).rejects.toThrow("issued generation collector");
  await expect(build.runWithNativeGenerationsV1([variant,"react","release"],{} as never,{} as never,undefined,async()=>{},()=>{})).rejects.toThrow("Live native site generation required");
  await expect(build.readNativeInputsV1(["foreign","react","release"])).rejects.toThrow("Exact native local-site selection");
 });
});

test("explicit component source refuses missing carrier before session or distribution lookup",async()=>{
 const {findWorkspaceRoot,withScriptProcessEnvelope,createScriptProcessEnvelope}=await import("@semio-tech/process/routing"),{createNativeBuildCallerCapabilitiesV1}=await import("../../../../../🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🟦️.ts"),{LocalSiteBuildScript}=await import("../📜️script.ts"),{LocalSiteSessionScript}=await import("../../../🔌️plugin/📇️registry/🎮️playground/🧭️session/🌐️static-site/🏗️producer/🟦️.ts");
 const workspace=findWorkspaceRoot(),variant=fixture.variant,caps=createNativeBuildCallerCapabilitiesV1(workspace,["dev","browser-site",variant,"release","--component-source="+"a".repeat(64)],"semio",{...process.env,SEMIO_BUILD_MODE:"release"});
 await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:pinned-carrier",maximumElapsedMilliseconds:10000},caps,Date.now()),async invocation=>{const build=new LocalSiteBuildScript(workspace,workspace,invocation),session=new LocalSiteSessionScript(workspace,workspace,invocation);await expect(session.run([variant])).rejects.toThrow("Exact selected native component source required");await expect(build.run([variant,"react","release"])).rejects.toThrow("Exact selected native component source required");await expect(build.runWithNativeGenerationsV1([variant,"react","release"],{} as never,{} as never,undefined,async()=>{},()=>{})).rejects.toThrow("Exact selected native component source required")});
});
