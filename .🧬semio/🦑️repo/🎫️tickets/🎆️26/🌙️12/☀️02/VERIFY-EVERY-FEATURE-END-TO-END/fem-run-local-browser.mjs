import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { fileURLToPath } from "node:url";
import { readVerifiedComponentInput } from "./exact-component-input.mjs";

const [raw, sha, stage, scope] = process.argv.slice(2);
assert.match(sha ?? "", /^[0-9a-f]{64}$/u);
assert.match(stage ?? "", /^[a-z0-9-]+$/u);
assert.ok(["stage-check", "interaction", "interaction-existing", "react-geometry-existing", "react-recovery-existing", "react-history-existing", "react-role-switch-existing", "react-palette-existing", "react-result-action-existing", "react-selection-policy-existing", "react-selection-mode-3d-existing", "react-3d-solve-failure-existing", "react-indexed-modes-existing", "unissued-refusal-existing"].includes(scope));
const reuse = scope.endsWith("-existing");

const emitter = process.env.FEM_DESCRIPTOR_EMITTER;
const emitterSha = process.env.FEM_DESCRIPTOR_EMITTER_SHA256;
if (!reuse) {
  assert.ok(emitter && emitterSha, "Provide the pinned descriptor emitter and its digest");
}
const rendererSha = "13639f82bc02156476dafde6401321592be340229d60a22dd45d3d7b4478cef0";
const runner = path => fileURLToPath(new URL(path, import.meta.url));
const descriptor = stage + "-descriptor";
const env = { ...process.env, FEM_PREVIEW_STORAGE: stage, FEM_PREVIEW_MANAGED_PLUGIN: "0",
  FEM_PREVIEW_WGPU: "1", FEM_PREVIEW_WGPU_DIAGNOSTIC: "1" };
delete env.FEM_WGPU_EXPECTED_GUEST_SHA256;
const run = (path, args, settings = {}) => Bun.spawn([process.execPath, runner(path), ...args], {
  env: { ...env, ...settings }, stdin: "ignore", stdout: "inherit", stderr: "inherit",
});

if (!reuse) {
  assert.equal(await run("./describe-exact-component.mjs", [emitter, raw, sha, descriptor, emitterSha]).exited, 0);
  assert.equal(await run("./fem-preview.ts", ["stage", raw, descriptor]).exited, 0);
}
const stageRoot = new URL("./🗑️generated/" + stage + "/", import.meta.url);
const identity = await Bun.file(new URL("local-build.json", stageRoot)).json();
assert.equal(identity.wasmSha256, sha);
if (reuse) {
  const descriptorRoot = new URL("../" + descriptor + "/", stageRoot);
  const input = await readVerifiedComponentInput(raw, fileURLToPath(descriptorRoot));
  assert.equal(input.identity.component, sha);
  assert.equal(input.identity.pack, identity.descriptorSha256);
}

const moduleRoute = "/🔌️plugin-modules/🏗️fem/semio_hub_fem_component.js";
const module = await Bun.file(new URL("🏗️fem/semio_hub_fem_component.js", stageRoot)).text();
const shims = [...new Set([...module.matchAll(/from ['"]([.][.]\/🪞️vendor\/[^'"]+)['"]/gu)].map(match => match[1]))];
assert.ok(shims.length > 0, "Generated component has no local Preview 2 imports");

const routes = [["2d", 6124, 6174], ["3d", 6126, 6175]];
const expectUnissuedRefusal = scope === "unissued-refusal-existing";
const reactUpstream = Number(process.env.FEM_REACT_UPSTREAM_PORT ?? 6087);
const recoveryUpstream = Number(process.env.FEM_REACT_RECOVERY_UPSTREAM_PORT ?? 6186);
const geometryProxy = Number(process.env.FEM_REACT_GEOMETRY_PROXY_PORT ?? 6176);
const recoveryProxy = Number(process.env.FEM_REACT_RECOVERY_PROXY_PORT ?? 6177);
const browserTag = process.env.FEM_BROWSER_RUN_TAG ?? "current-react";
assert.match(browserTag, /^[a-z0-9-]+$/u);
for (const port of [reactUpstream, recoveryUpstream, geometryProxy, recoveryProxy]) {
  assert.ok(Number.isInteger(port) && port > 0 && port < 65536);
}
assert.notEqual(reactUpstream, geometryProxy);
assert.notEqual(recoveryUpstream, recoveryProxy);
const resultRoutes = [["2d", recoveryUpstream, recoveryProxy], ["3d", reactUpstream, geometryProxy]];
const resultDimension = process.env.FEM_RESULT_ACTION_DIMENSION;
const selectedRoutes = (scope === "react-recovery-existing" || scope === "react-palette-existing" || scope === "react-selection-policy-existing") ? [["2d", recoveryUpstream, recoveryProxy]] :
  scope === "react-result-action-existing" ? resultRoutes.filter(([dimension]) => !resultDimension || resultDimension === dimension) :
  scope === "react-role-switch-existing" ? resultRoutes :
  (scope === "react-geometry-existing" || scope === "react-history-existing" || scope === "react-selection-mode-3d-existing" || scope === "react-3d-solve-failure-existing") ? [["3d", reactUpstream, geometryProxy]] :
  scope === "react-indexed-modes-existing" ? [["2d", Number(process.env.FEM_STAGE_CHECK_UPSTREAM_PORT ?? recoveryUpstream), recoveryProxy], ["3d", reactUpstream, geometryProxy]] :
  scope === "stage-check" ? [["2d", Number(process.env.FEM_STAGE_CHECK_UPSTREAM_PORT ?? routes[0][1]), 6174]] :
  expectUnissuedRefusal ? routes.slice(0, 1) : routes;
assert.ok(selectedRoutes.length > 0, "Select a published FEM result dimension");
for (const [dimension, upstream, port] of selectedRoutes) {
  const origin = "http://127.0.0.1:" + port;
  const serve = run("./fem-preview.ts", ["serve", String(upstream), String(port)]);
  try {
    let ready = false;
    const deadline = performance.now() + 90_000;
    while (!ready && serve.exitCode === null && performance.now() < deadline) {
      ready = Boolean((await fetch(new URL(moduleRoute, origin), {
        method: "HEAD", signal: AbortSignal.timeout(1000),
      }).catch(() => undefined))?.ok);
      if (!ready) await Bun.sleep(125);
    }
    assert.ok(ready, serve.exitCode === null ?
      "Local FEM component did not become ready after hashing the staged inputs" :
      "Local FEM preview exited before readiness with status " + serve.exitCode);
    for (const specifier of shims) {
      const url = new URL(specifier, new URL(moduleRoute, origin));
      const response = await fetch(url, { signal: AbortSignal.timeout(5000) });
      assert.equal(response.status, 200, url.pathname);
      assert.equal(response.headers.get("content-type"), "text/javascript", url.pathname);
      const relative = specifier.slice(3);
      assert.deepEqual(new Uint8Array(await response.arrayBuffer()),
        new Uint8Array(await Bun.file(new URL(relative, stageRoot)).arrayBuffer()), url.pathname);
    }
    const componentCore = await fetch(new URL(moduleRoute.replace(/\.js$/u, ".core.wasm"), origin), { signal: AbortSignal.timeout(180000) });
    assert.equal(componentCore.status, 200);
    assert.ok(componentCore.body, "The preview returned no Wasm body");
    const hash = createHash("sha256");
    let coreBytes = 0;
    for await (const chunk of componentCore.body) { hash.update(chunk); coreBytes += chunk.byteLength; }
    const coreSha256 = hash.digest("hex");
    assert.equal(coreSha256, identity.coreSha256, "The preview served a different Wasm core");
    assert.ok(coreBytes > 0, "The preview served an empty Wasm core");
    const receipt = await fetch(new URL("./🧾️receipt.json", new URL(moduleRoute, origin)));
    assert.equal(receipt.status, 404);
    console.log(JSON.stringify({ dimension, origin, coreSha256, coreBytes, verifiedShimImports: shims.length }));
    if (scope === "react-3d-solve-failure-existing") {
      const recovery = run("./fem-solve-failure.mjs", ["--url=" + origin + "/?plugin=fem3d&role=editor"]);
      if (await recovery.exited !== 0) process.exitCode = 1;
    } else if (scope === "react-selection-mode-3d-existing") {
      const selection = run("../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/run.mjs", ["3d", "--url", origin + "/?plugin=fem3d&role=editor", "--only", "act.setSelectionMode", "--out", runner("./🗑️generated/" + stage + "-3d-selection-mode"), "--append"]);
      if (await selection.exited !== 0) process.exitCode = 1;
    } else if (scope === "react-selection-policy-existing") {
      const selection = await run("./fem2d-palette-selection-workflow.mjs", [origin + "/?plugin=fem2d&role=editor", "--diagnostic-selection"]).exited;
      if (selection !== 0) process.exitCode = 1;
    } else if (scope === "react-result-action-existing") {
      const action = dimension === "2d"
        ? run("./fem2d-palette-selection-workflow.mjs", [origin + "/?plugin=fem2d&role=editor", "--diagnostic-result-action"])
        : run("../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/run.mjs", ["3d", "--url", origin + "/?plugin=fem3d&role=editor", "--only", "act.setResultDisplay", "--out", runner("./🗑️generated/" + stage + "-3d-results-palette"), "--append"]);
      if (await action.exited !== 0) process.exitCode = 1;
    } else if (scope === "react-palette-existing") {
      const response = await fetch(new URL("./🔣️.json", new URL(moduleRoute, origin)), { signal: AbortSignal.timeout(10000) });
      assert.equal(response.status, 200);
      const served = await response.json();
      const emitted = await Bun.file(new URL("🏗️fem/🔣️.json", stageRoot)).json();
      assert.deepEqual(served, emitted, "The preview served a different descriptor projection");
      const editor = served.manifest.apps.find(app => app.id === "s.fem.fem2d@1/*#editor");
      assert.ok(editor, "FEM 2D editor is present in the issued descriptor");
      const policy = Object.fromEntries(editor.utilities.map(utility => [utility.id, utility.allowsActionsWhileActive]));
      console.log(JSON.stringify({ dimension, editorUtilityActionPolicy: policy }));
      assert.deepEqual(policy, { selectDirect: true, selectMarquee: true, selectLasso: true, transformMove: false, transform: false }, "Issued FEM 2D utility policy must already match the current editor");
      const palette = await run("./fem2d-palette-selection-workflow.mjs", [origin + "/?plugin=fem2d&role=editor"]).exited;
      assert.equal(palette, 0, "FEM 2D palette workflow requires a passing browser replay");
    } else if (scope === "react-recovery-existing") {
      const result = await run("./fem-2d-solve-recovery.mjs", [], {
        FEM2D_URL: origin + "/?plugin=fem2d",
        FEM2D_TAG: stage + "-" + browserTag,
      }).exited;
      if (result !== 0) process.exitCode = 1;
    } else if (scope === "react-role-switch-existing") {
      const role = await run("./fem-viewer-role-replay.mjs", [dimension, origin, stage + "-role-switch-" + dimension]).exited;
      const results = await run("./fem-result-source-return.mjs", [dimension, origin, stage + "-results-return-" + dimension]).exited;
      if (role !== 0 || results !== 0) process.exitCode = 1;
    } else if (scope === "react-indexed-modes-existing") {
      const modes = run("./fem3d-indexed-modes.mjs", [], {
        FEM_INDEXED_MODES_URL: origin + "/?plugin=fem" + dimension + "&role=editor",
        FEM_INDEXED_MODES_DIM: dimension,
        FEM_INDEXED_MODES_CORE_SHA256: coreSha256, FEM_INDEXED_MODES_CORE_BYTES: String(coreBytes),
        FEM_INDEXED_MODES_TAG: stage + "-" + dimension + "-indexed-modes",
      });
      const result = await modes.exited;
      console.log(JSON.stringify({ dimension, modeCountReplayExit: result }));
      if (result !== 0) process.exitCode = 1;
    } else if (scope === "react-history-existing") {
      const result = await run("./fem-live-history.mjs", ["fem3d", stage, origin, "axis-repaired-history"]).exited;
      if (result !== 0) process.exitCode = 1;
    } else if (scope === "react-geometry-existing") {
      const result = await run("./fem-deformation-geometry.mjs", [origin + "/?plugin=fem3d"], {
        FEM_BROWSER_WEBGPU: "1",
        FEM_DEFORMATION_EDIT_TIMEOUT_MS: "180000",
      }).exited;
      if (result !== 0) process.exitCode = 1;
      const browserUrl = origin + "/?plugin=fem3d";
      const editResults = [];
      for (const [probe, args] of [
        ["./fem-current-3d-edits.mjs", [browserUrl, stage]],
        ["./fem-section-3d.mjs", [browserUrl]],
      ]) {
        const exitCode = await run(probe, args).exited;
        editResults.push({ probe, exitCode });
        if (exitCode !== 0) process.exitCode = 1;
      }
      console.log(JSON.stringify({ dimension, guest: sha, editResults }));
    } else if (scope !== "stage-check") {
      const label = stage + "-" + dimension + (expectUnissuedRefusal ? "-receipt-refusal" : "");
      const interaction = run("./fem-wgpu-interaction.mjs", [origin + "/?plugin=fem" + dimension], {
        FEM_WGPU_RUN: label,
        FEM_WGPU_EXPECTED_GUEST_CORE_SHA256: identity.coreSha256,
        FEM_WGPU_EXPECTED_WASM_SHA256: rendererSha,
        FEM_WGPU_EXPECTED_WASM_BYTES: "137068587",
        FEM_WGPU_FRAME_TIMEOUT_MS: "450000",
        FEM_WGPU_COMPARE_2D_PIXELS: dimension === "2d" ? "1" : "0",
        FEM_WGPU_EDIT_GUEST_TRACE: "1",
        FEM_WGPU_KEYBOARD_CONTROL: "0",
        FEM_WGPU_SEMANTIC_ONLY: "0",
      });
      const result = await interaction.exited;
      if (expectUnissuedRefusal) {
        assert.equal(result, 1);
        const evidence = await Bun.file(new URL("./🗑️generated/" + label + "/evidence.json", import.meta.url)).json();
        assert.equal(evidence.stage, "shell-loaded");
        assert.match(evidence.failure, /worker-boot-failed.*plugin\.descriptor-invalid.*receipt\.json.*HTTP 404/u);
        assert.equal(evidence.milestonesMs["first-frame"], undefined);
        console.log(JSON.stringify({ dimension, expectedReceiptRefusal: evidence.failure, milestonesMs: evidence.milestonesMs }));
      } else if (result !== 0) {
        process.exitCode = 1;
      }
    }
  } finally {
    if (serve.exitCode === null) serve.kill();
    await serve.exited;
  }
}
