import { lstat, realpath } from "node:fs/promises";
import { basename, dirname, join, relative, resolve, sep } from "node:path";
import { createQualificationReceipt, productionGates, publishQualificationReceipt } from "./cad-qualification-receipt.mjs";
import { verifyPackedCadCore } from "./cad-packed-core.mjs";
import { qualificationChild } from "./qualification-child-environment.mjs";
import { serveStaticSite } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";

const [stage, release, core, ...options] = process.argv.slice(2);
const receiptFlag = "--qualification-receipt=";
const rosterFlag = "--native-roster=";
const outputs = options.filter(option => option.startsWith(receiptFlag));
const rosters = options.filter(option => option.startsWith(rosterFlag));
const selected = options.filter(option => !option.startsWith(receiptFlag) && !option.startsWith(rosterFlag));
const strict = selected.length === 1 && selected[0] === "production";
if (selected.includes("production") !== strict || outputs.length !== Number(strict) || rosters.length !== Number(strict) ||
    strict && (!outputs[0].slice(receiptFlag.length) || !rosters[0].slice(rosterFlag.length))) {
  throw Error("Production requires exactly: production --qualification-receipt=<new generated path> --native-roster=<proof>");
}
const roster = strict ? resolve(rosters[0].slice(rosterFlag.length)) : undefined;
if (!stage || !/^[0-9a-f]{12}$/.test(release) || !/^[0-9a-f]{64}$/.test(core)) {
  throw new Error("Usage: qualify-candidate.mjs stage release core-sha256 [gate ...]");
}
async function sha256(name) {
  return new Bun.CryptoHasher("sha256").update(await Bun.file(join(stage, name)).arrayBuffer()).digest("hex");
}
const manifestName = "semio-site.json";
const manifest = await Bun.file(join(stage, manifestName)).json();
const receiptFile = Bun.file(join(stage, ".static-site.json"));
const packedReceipt = await receiptFile.exists() ? await receiptFile.json() : undefined;
if (manifest.release !== release) throw new Error("The candidate release differs from the requested identity");
await verifyPackedCadCore(stage, manifest, packedReceipt, core);
const ticket = join(import.meta.dirname, "..");
const pins = {
  CAD_NATIVE_STATIC_SITE: "1",
  CAD_EXPECTED_RELEASE: release,
  CAD_EXPECTED_INDEX_SHA256: await sha256("index.html"),
  CAD_EXPECTED_PACKED_SHA256: await sha256(manifestName),
};
let output;
if (strict) {
  const path = resolve(outputs[0].slice(receiptFlag.length));
  const folder = await realpath(dirname(path));
  const generated = await realpath(join(ticket, "🗑️generated"));
  const distance = relative(generated, folder);
  output = join(folder, basename(path));
  const canonicalStage = await realpath(stage);
  if (distance === ".." || distance.startsWith(".." + sep) || resolve(generated, distance) !== folder ||
      output === canonicalStage || output.startsWith(canonicalStage + sep) || output.length > 256) {
    throw Error("Use a new receipt path under the ticket generated folder outside the stage");
  }
  const prior = await lstat(output).catch(error => {
    if (error.code !== "ENOENT") throw error;
  });
  if (prior) throw Error("The qualification receipt path already exists");
}
const receiptName = ".static-site.json";
const receiptSha = strict ? await sha256(receiptName) : null;
let nativeRosterSha256;
async function verifyPackedFiles() {
  const checker = Bun.spawn(["repo", "tools", "exec", "--light", "python", "--", "-I",
    join(ticket, "production/verify-cad-native-site.py"), stage, "--require-extensions", "--native-roster", roster], {
    stdout: "pipe", stderr: "inherit",
  });
  const result = await new Response(checker.stdout).text();
  console.log(result.trim());
  const proofLines = result.split("\n").filter(line => line.startsWith("{"));
  if (await checker.exited !== 0 || proofLines.length !== 1 || await sha256(receiptName) !== receiptSha) {
    throw new Error("The candidate files differ from the production release receipt");
  }
  const proof = JSON.parse(proofLines[0]);
  if (proof.release !== release || proof.core?.sha256 !== core || proof.indexSha256 !== pins.CAD_EXPECTED_INDEX_SHA256 ||
      proof.browserManifestSha256 !== pins.CAD_EXPECTED_PACKED_SHA256 || !/^[0-9a-f]{64}$/u.test(proof.nativeRosterSha256 ?? "") ||
      (nativeRosterSha256 !== undefined && nativeRosterSha256 !== proof.nativeRosterSha256)) {
    throw new Error("The candidate or native roster differs from the production pins");
  }
  nativeRosterSha256 = proof.nativeRosterSha256;
}
if (strict) await verifyPackedFiles();
const {server, origin} = await serveStaticSite(stage);
const web = new URL("/", origin).href;
const cad = new URL("/?plugin=cad&role=editor&example=default", origin).href;
const gates = {
  unsupported: ["production/unsupported-browser-run.mjs", [web], {}],
  pointer: ["cad-materials-planes-browser-dec26.mjs", [stage, "--reuse-example", "--require-artifact-aria", "--require-pointer-fold"], {...pins, ONLY: "material,plane,layer"}],
  material: ["cad-materials-planes-browser-dec26.mjs", [stage, "--reuse-example", "--require-artifact-aria"], {...pins, ONLY: "material"}],
  save: ["cad-release-workflows-dec26.mjs", [stage, release, "--core-sha256=" + core], {}],
  offline: ["cad-release-workflows-dec26.mjs", [stage, release, "--core-sha256=" + core, "--offline-edit"], {}],
  camera: ["cad-release-workflows-dec26.mjs", [stage, release, "--core-sha256=" + core, "--window-camera"], {}],
  "camera-stability": ["cad-camera-scene-updates-dec28.mjs", [stage, release, "moved"], {...pins, CAD_CAMERA_RIG_TRACE: "0"}],
  workspace: ["cad-workspaces-browser-dec26.mjs", [stage, release], {}],
  preview: ["production/preview-commit-run.mjs", [web], {}],
  responsive: ["cad-responsive-browser-dec26.mjs", [stage, release], {CAD_VERIFY_TOUCH_TARGETS: "1"}],
  keyboard: ["production/numeric-line-sphere-run.mjs", [web, "--reuse-example", "--require-keyboard"], {}],
  step: ["production/reimport-run.mjs", [web, "step"], {CAD_STRICT_ROUNDTRIP: "1"}],
  formats: ["production/reimport-run.mjs", [web, "dxf,dwg,ifc,gltf,glb,stl,ply,png,svg"], {CAD_STRICT_ROUNDTRIP: "1"}],
  pictures: ["production/reimport-run.mjs", [web, "png,svg"], {CAD_STRICT_ROUNDTRIP: "1"}],
  cancel: ["production/import-cancel-accepted-run.mjs", [web], {CAD_CANCEL_FIXTURE: "scene"}],
  "cancel-active": ["production/import-cancel-accepted-run.mjs", [web], {CAD_CANCEL_FIXTURE: "scene", CAD_CANCEL_WAIT_PROGRESS: "1"}],
  "obj-copy": ["production/import-cancel-accepted-run.mjs", [web], {CAD_CANCEL_FIXTURE: "obj", CAD_IMPORT_VERIFY_ONLY: "1"}],
  large: ["production/full-copy-edge-run.mjs", [web, join(ticket, "production/full-copy-500.json"), "400", "example"], {VERIFY_RELOAD: "1"}],
  stress: ["production/full-copy-edge-run.mjs", [web, join(ticket, "production/full-copy-500.json"), "400", "example"], {VERIFY_RELOAD: "1", FRESH_DUPLICATE: "1"}],
};
const optionalGates = {
  "brep-artifact": ["cad-brep-artifact-browser.mjs", [stage], pins],
  "building-step": ["production/cad-building-step-run.mjs", [web, release], pins],
  "extension-runtime": ["production/cad-extension-runtime-gate.mjs", [cad], {...pins, CAD_REQUIRE_EXTENSIONS: "1", CAD_REQUIRE_EXTENSION_AUTOLOAD: "1"}],
  "extension-inspector": ["production/native-extension-inspector-run.mjs", [cad], pins],
  startup: ["production/cad-startup-resources.mjs", [cad], pins],
  "startup-cache-pause": ["production/cad-startup-cache-pause-run.mjs", [cad], pins],
  "action-inventory": ["production/actions-run.mjs", [cad], { ...pins, LIST: "1", PANEL: "1", CAD_ACTION_INTERACTION_WITNESS: "1" }],
  "tool-starts": ["production/cad-tool-starts-run.mjs", [cad], pins],
  "german-tool-starts": ["production/cad-tool-starts-run.mjs", [cad, "--german"], pins],
  "boolean-preview": ["production/cad-boolean-preview-run.mjs", [cad], pins],
  "isolated-select-all": ["production/cad-isolated-select-all-run.mjs", [cad], pins],
};
const fullRelease = [...Object.keys(gates), ...Object.keys(optionalGates)];
const names = strict ? productionGates : selected.length ? [...new Set(selected)] : Object.keys(gates);
const results = [];
let postVerified = false;
try {
  if (strict && (fullRelease.length !== productionGates.length ||
      fullRelease.some((name, index) => name !== productionGates[index]))) {
    throw Error("Production gate policy differs from the runner catalogue");
  }
  for (const name of names) {
    const catalogue = Object.hasOwn(optionalGates, name) ? optionalGates : gates;
    if (!Object.hasOwn(catalogue, name)) throw new Error("Unknown gate " + name);
    const [script, args, env] = catalogue[name];
    console.log("Browser gate", release, name, "starting");
    const invocation = qualificationChild([process.execPath, join(ticket, script), ...args], process.env, strict, env);
    const child = Bun.spawn(invocation.command, {env: invocation.env, stdout: "inherit", stderr: "inherit"});
    const code = await child.exited;
    console.log("Browser gate", release, name, "exit", code);
    results.push({name, exit: code});
  }
  if (await sha256("index.html") !== pins.CAD_EXPECTED_INDEX_SHA256 || await sha256(manifestName) !== pins.CAD_EXPECTED_PACKED_SHA256) {
    throw new Error("The candidate changed during browser qualification");
  }
  if (strict) {
    await verifyPackedFiles();
    postVerified = true;
  }
} finally {
  server.closeAllConnections();
  await new Promise((resolve, reject) => server.close(error => error ? reject(error) : resolve()));
}
const failed = results.some(({exit}) => exit !== 0);
if (output && !failed) {
  const receipt = createQualificationReceipt({
    release, coreSha256: core, indexSha256: pins.CAD_EXPECTED_INDEX_SHA256,
    manifestSha256: pins.CAD_EXPECTED_PACKED_SHA256, packedReceiptSha256: receiptSha, nativeRosterSha256,
  }, results, strict, postVerified);
  await publishQualificationReceipt(output, receipt);
  console.log("CAD production qualification receipt", output);
}
process.exitCode = failed ? 1 : 0;
