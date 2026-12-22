import { readFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const sourceRoot = process.argv[2];
const expectedEmitterSha256 = process.argv[3];
if (!sourceRoot || !/^[a-f0-9]{64}$/.test(expectedEmitterSha256 ?? "")) throw Error("expected the held source root and emitter digest");

const load = (path: string) => import(pathToFileURL(resolve(sourceRoot, path)).href);
const root = "🌎️hub/🧩️compositions/🌀️procedural/🧩️component";
const registry = await load("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts");
const json = readFileSync(join(root, "🔣️.json")), pack = readFileSync(join(root, "🛂️.descriptor.semio"));
const pair = registry.verifySemanticDescriptorPairBytesV1(json, pack);
if (pair.pluginId !== "procedural") throw Error("wrong plugin identity");
const document = JSON.parse(json.toString()), apps = document.manifest.apps;
for (const dimension of ["2d", "3d"]) for (const role of ["editor", "viewer"]) {
 const app = apps.find((row: any) => row.id === `s.procedural.generation${dimension}@1/*#${role}`);
 if (!app) throw Error("missing "+dimension+" "+role);
 const commands = ["setContributions", "flowEvalTick", "flowEvalResolve", ...(dimension === "3d" ? ["flowTessellateResolve", "flowEvalRelease", "flowTessellateCancelResolve"] : [])];
 for (const id of commands) if (!app.commands.some((row: any) => row.id === id)) throw Error(app.id+" missing "+id);
 if (!app.tools.some((row: any) => row.id === "previewEval")) throw Error(app.id+" missing previewEval");
 if (role === "viewer" && !app.modes.some((mode: any) => mode.id === "view" && mode.tools.includes("previewEval"))) throw Error(app.id+" view mode is not armed");
}
const viewer2 = apps.find((row: any) => row.id === "s.procedural.generation2d@1/*#viewer");
if (!viewer2.windowKinds.some((row: any) => row.id === "generation2d-view-preview" && row.bodyKey === "generation2d.view.preview")) throw Error("2D viewer preview binding missing");
const contract = await load("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/📋️contract/🟦️.ts");
const receiptModule = await load("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🟦️.ts");
const intent = {version:1,mode:"prototype",pluginId:"procedural",cratePath:root+"/📦️packages/🦀️rust"};
const layout = contract.componentModelLayoutV1(resolve(".cache/b/p/m"), intent);
const head = contract.readComponentModelHeadV1(JSON.parse(readFileSync(layout.head,"utf8")));
const generation = contract.componentModelGenerationPathV1(layout, head.generation);
const modelPack = readFileSync(join(generation,"🛂️.descriptor.semio"));
const modelPair = registry.verifySemanticDescriptorPairBytesV1(readFileSync(join(generation,"🔣️.json")), modelPack);
const receipt = receiptModule.readComponentReceiptV1(join(generation,"🧾️receipt.json"));
const wasm = readFileSync(join(generation,"📦️component.wasm"));
const sha = (data: Uint8Array) => createHash("sha256").update(data).digest("hex");
if (modelPair.semanticSha256 !== pair.semanticSha256) throw Error("source and model descriptors differ");
if (!receiptModule.componentReceiptBindsV1(receipt,{profile:"prototype",pluginId:"procedural",packageId:pair.packageId,wasmSha256:sha(wasm),semanticDescriptorSha256:modelPair.semanticSha256}) || receipt.wasmBytes !== wasm.length) throw Error("model receipt does not bind component and descriptor");
const sourcesApi = await load("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts");
const checkout = await load("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/📸️provenance/🟦️.ts");
const emitter = await load("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🛠️emitter/📋️contract/🟦️.ts");
const sources = sourcesApi.parseComponentSourcesV1(readFileSync(join(generation, sourcesApi.COMPONENT_SOURCES_FILE), "utf8"));
if (sources.sourceTreeDigest !== receipt.sourceTreeDigest) throw Error("source evidence differs from the model receipt");
await checkout.assertComponentCheckoutProvenanceV1(resolve(sourceRoot), { sourceTreeDigest: sources.sourceTreeDigest, sources: sources.rows });
const binding = emitter.readDescriptorEmitterBindingV1(JSON.parse(readFileSync(join(generation, emitter.descriptorEmitterBindingPolicyV1.name), "utf8")), { mode: "prototype", componentSha256: sha(wasm), semanticSha256: pair.semanticSha256 });
if (binding.emitter.binarySha256 !== expectedEmitterSha256) throw Error("model does not bind the newly published emitter");
if (wasm.subarray(0, 8).toString("hex") !== "0061736d0d000100") throw Error("model payload is not a Wasm component");
console.log(JSON.stringify({pluginId:pair.pluginId,packageId:pair.packageId,descriptorSha256:pair.semanticSha256,generation:head.generation,sourceRows:sources.rows.length, sourceTreeDigest:receipt.sourceTreeDigest, provenanceSha256:receipt.provenanceSha256, wasmSha256:receipt.wasmSha256, emitterSha256:binding.emitter.binarySha256}));
