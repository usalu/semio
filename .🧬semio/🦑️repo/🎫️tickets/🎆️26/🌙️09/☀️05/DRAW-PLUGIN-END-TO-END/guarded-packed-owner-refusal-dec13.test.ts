import assert from "node:assert/strict";
import { execFile, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdirSync, writeFileSync } from "node:fs";
import { mkdtemp, mkdir, readFile, readdir, rm, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { promisify } from "node:util";
import { test } from "bun:test";

const framework = new URL("../../../../../../../🧰️framework/", import.meta.url);
const library = new URL("🛍️products/🦑️repo/🔨️modules/📚️library/", framework);
const owner = new URL("🎛️commands/🛠️dev/📸️cut/🟦️.ts", library);
const parser = new URL("🎛️commands/🛠️dev/🌱️birth/📨️playground-request/🟦️.ts", library);
const checkout = new URL("🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts", framework);
const landPath = new URL("🏗️build/🚉️land/🟦️.ts", library);
const generator = fileURLToPath(new URL("./stage-playground-pinned-generation-dec12.py", import.meta.url));
const generated = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
const sha = value => createHash("sha256").update(value).digest("hex");
const replacements = new Map([
    [fileURLToPath(owner), await readFile(join(generated, "gp.ts"), "utf8")],
    [fileURLToPath(parser), await readFile(join(generated, "gparser.ts"), "utf8")],
    [fileURLToPath(checkout), await readFile(join(generated, "gcv.ts"), "utf8")],
    [fileURLToPath(landPath), await readFile(join(generated, "gl.ts"), "utf8")],
]);
Bun.plugin({
    name: "Guarded playground owner",
    setup(builder) {
        for (const [path, contents] of replacements)
            builder.onLoad({ filter: new RegExp("^" + RegExp.escape(path) + "$", "u") }, () => ({ contents, loader: "ts" }));
    },
});
const { withOwnedPlaygroundStageV1, withOwnedGuardedPlaygroundPreparedCutV1, requireOwnedPlaygroundStageV1 } = await import(owner.href);
const { checkoutSnapshotProtocolV1, requireCheckoutSnapshotRootV1, retireCheckoutSnapshotV1,
    verifyCheckoutSnapshotV1, withGuardedCheckoutEditsV1 } = await import(checkout.href);
const { checkoutSnapshotShortBaseV1 } = await import(new URL("🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🏠️short-base/🟦️.ts", framework).href);
const { landCheckoutV1, landStageGenerationV1, withLandStageWriterV1 } = await import(landPath.href);
const { createNativeBuildCallerCapabilitiesV1 } = await import(new URL("🏗️build/📥️caller/🟦️.ts", library).href);
const { createScriptProcessEnvelope, withScriptProcessEnvelope, createIssuedResourceControlV1 } = await import(
    new URL("🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts", framework).href
);
const { nativeCallerPhaseV1 } = await import(new URL("⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts", library).href);
const { cargoPreparationControlV1 } = await import(new URL("⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🛠️preparation/🟦️.ts", library).href);
const { withPreparedCargoDependencyBatchV1, requireHeldCargoPreparationV1 } = await import(new URL("🗂️workspaces/🦀️cargo/🛠️preparation/🟦️.ts", library).href);

test.each(["ldp3","ldp4","ldp5","ldp6"])("unissued packed subject %s cannot enter the actual stage owner", async label => {
 const workspace=process.cwd(), stage=join(generated,label);
 const digest=JSON.parse(await readFile(join(generated,`land-packed-encoding-oracle-${label}-dec13.json`),"utf8")).digest;
 const argv=["dev","playground","draw","react","prototype","--source-cut"];
 const capabilities=createNativeBuildCallerCapabilitiesV1(workspace,argv,"nx",{SEMIO_BUILD_MODE:"prototype"});
 let entered=false;
 await assert.rejects(withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"packed-refusal-test",maximumElapsedMilliseconds:60000},capabilities,Date.now()),async invocation=>{
  const control=createIssuedResourceControlV1(invocation,"packed-refusal-test",0);
  await withOwnedPlaygroundStageV1(workspace,invocation,argv,control,{root:workspace,directory:stage,digest},async()=>{entered=true});
 }), /Exact stage workspace and independent generation required/);
 assert.equal(entered,false);
});
