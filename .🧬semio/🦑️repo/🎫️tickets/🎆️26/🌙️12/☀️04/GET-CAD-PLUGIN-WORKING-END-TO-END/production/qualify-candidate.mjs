import { join } from "node:path";
import { serveStaticSite } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";

const [stage, release, core, ...selected] = process.argv.slice(2);
if (!stage || !/^[0-9a-f]{12}$/.test(release) || !/^[0-9a-f]{64}$/.test(core)) {
  throw new Error("Usage: qualify-candidate.mjs stage release core-sha256 [gate ...]");
}
async function sha256(name) {
  return new Bun.CryptoHasher("sha256").update(await Bun.file(join(stage, name)).arrayBuffer()).digest("hex");
}
const ticket = join(import.meta.dirname, "..");
const pins = {
  CAD_NATIVE_STATIC_SITE: "1",
  CAD_EXPECTED_RELEASE: release,
  CAD_EXPECTED_INDEX_SHA256: await sha256("index.html"),
  CAD_EXPECTED_PACKED_SHA256: await sha256("semio-site.json"),
};
const {server, origin} = await serveStaticSite(stage);
const web = new URL("/", origin).href;
const gates = {
  unsupported: ["production/unsupported-browser-run.mjs", [web], {}],
  pointer: ["cad-materials-planes-browser-dec26.mjs", [stage, "--reuse-example", "--require-artifact-aria", "--require-pointer-fold"], {...pins, ONLY: "material,plane,layer"}],
  material: ["cad-materials-planes-browser-dec26.mjs", [stage, "--reuse-example", "--require-artifact-aria"], {...pins, ONLY: "material"}],
  save: ["cad-release-workflows-dec26.mjs", [stage, release, "--core-sha256=" + core], {}],
  offline: ["cad-release-workflows-dec26.mjs", [stage, release, "--core-sha256=" + core, "--offline-edit"], {}],
  camera: ["cad-release-workflows-dec26.mjs", [stage, release, "--core-sha256=" + core, "--window-camera"], {}],
  workspace: ["cad-workspaces-browser-dec26.mjs", [stage, release], {}],
  preview: ["production/preview-commit-run.mjs", [web], {}],
  responsive: ["cad-responsive-browser-dec26.mjs", [stage, release], {}],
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
const names = selected.length ? selected : Object.keys(gates);
let failures = 0;
try {
  for (const name of names) {
    if (!Object.hasOwn(gates, name)) throw new Error("Unknown gate " + name);
    const [script, args, env] = gates[name];
    console.log("Browser gate", release, name, "starting");
    const child = Bun.spawn([process.execPath, join(ticket, script), ...args], {
      env: {...process.env, ...env}, stdout: "inherit", stderr: "inherit",
    });
    const code = await child.exited;
    console.log("Browser gate", release, name, "exit", code);
    if (code !== 0) failures++;
  }
} finally {
  server.closeAllConnections();
  await new Promise(resolve => server.close(resolve));
}
process.exitCode = failures ? 1 : 0;
