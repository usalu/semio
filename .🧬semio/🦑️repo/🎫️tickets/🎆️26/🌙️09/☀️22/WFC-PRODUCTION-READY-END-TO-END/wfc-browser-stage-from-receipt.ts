import assert from "node:assert/strict";
import { writeFile } from "node:fs/promises";
import { join, normalize } from "node:path";
import { componentFileSha256 } from "../../../🌙️12/☀️02/VERIFY-EVERY-FEATURE-END-TO-END/exact-component-input.mjs";
import { verifyWfcComponentReceipt } from "./wfc-component-receipt.ts";

const [revision, mode] = process.argv.slice(2);
assert.match(revision ?? "", /^r[1-9]\d*$/u);
assert.ok(mode === undefined || mode === "--verify");
const generated = join(import.meta.dir, "🗑️generated");
const { receipt, receiptSha256, artifact, retained } = await verifyWfcComponentReceipt(generated, revision, true);
const selected = new Map(receipt.units.flatMap(row => row.inputs).filter(row => {
  const path = normalize(row.path).replaceAll("\\", "/");
  return row.kind === "file" && row.sha256 !== null && (
    path.includes("/🌎️hub/🧩️compositions/🀄️wfc/") && (path.endsWith("/🦀️.rs") || path.endsWith("/Cargo.toml"))
    || path.includes("/🀄️wfc/🗿️artifacts/") && (
      path.endsWith("/✏️editor/🦀️.rs") || path.endsWith("/👁️viewer/🎭️modes/👁️view/🦀️.rs") || path.endsWith("/🔺️diff/🧳️retained.rs") || /\/(🪣️?fill|👁️preview|🧊️preview|🧳️retained|🧩️output|🔣️fill|📑️fill|🌡️fill|🧭️dispatch-and-artifact-editor|🔗️graph-view-and-editor)\/🦀️\.rs$/u.test(path)
    )
    || /\/💧️hydration\/(?:[^/]+\/)*(?:📥️mutation\/|✉️edit-decoding\/)?🦀️\.rs$/u.test(path)
    || /\/🗣️dsl\/(?:🫴️receiving|🧬️schema\/🫴️receiving\/📥️owned)(?:\/[^/]+)*\/🦀️\.rs$/u.test(path)
    || path.endsWith("/⏯️tool-run/📨️payload/🌊️stream/🦀️.rs")
    || path.endsWith("/🏪️store/⚙️engine/🧳️bundle/🦀️.rs")
    || path.endsWith("/🏪️store/📬️paged-one-item/🧬️mutation-apply/🦀️.rs")
    || path.endsWith("/🏪️store/🔁️replay/🎮️operation/📦️packages/🦀️rust/Cargo.toml")
    || path.endsWith("/🔌️plugin/⏯️tool-run/🎞️tick/🎮️operations/📦️packages/🦀️rust/Cargo.toml")
    || path.endsWith("/🪡️field/🧳️preparation/🦀️.rs")
  );
}).map(row => [`${normalize(row.path)}:${row.sha256}`, { ...row, path: normalize(row.path) }]));
const inputs = await Promise.all([...selected.values()].map(async row => ({ ...row, currentSha256: await Bun.file(row.path).exists() ? await componentFileSha256(row.path) : null })));
const evidence = { revision, receiptSha256, observed: artifact.path, retained, size: Bun.file(retained).size, sha256: artifact.sha256, inputs };
await writeFile(join(generated, `wfc-component-current-${revision}-verified.json`), JSON.stringify(evidence, null, 2));
const differsFromWorkingTree = inputs.filter(row => row.sha256 !== row.currentSha256);
console.log(JSON.stringify({ ...evidence, inputs: inputs.length, differsFromWorkingTree }));
const bitmapInputs = inputs.map(row => row.path.replaceAll("\\", "/")).filter(path => path.includes("/🖼️bitmap/"));
assert.ok(bitmapInputs.some(path => path.endsWith("/🪟️windows/🧩️output/🦀️.rs")), "Cargo receipt must identify the Bitmap output action owner");
assert.ok(bitmapInputs.some(path => path.endsWith("/👁️viewer/🎭️modes/👁️view/🦀️.rs")), "Cargo receipt must identify the Bitmap layer producer");
assert.deepEqual(differsFromWorkingTree, [], "Selected Cargo inputs changed since the component build");
if (mode !== "--verify") {
  const suffix = process.platform === "win32" ? ".exe" : "";
  const transpiler = process.env.WFC_TRANSPILER ?? join(generated, "transpile", "t", "debug", "semio-native-transpile" + suffix);
  const transpilerSha256 = process.env.WFC_TRANSPILER_SHA256 ?? "5a3755ab52b8d98df8415ea4bb4efbfc8901e627722e7e932ec2fc129d341c7c";
  assert.equal(await componentFileSha256(transpiler), transpilerSha256);
  const emitter = process.env.WFC_EMITTER ?? join(generated, "emitter", "t", "debug", "semio-plugin-describe" + suffix);
  const emitterSha256 = process.env.WFC_EMITTER_SHA256 ?? "56114f7d7364bf969c01cb299dd57b540c502ccd2912ba5cd0d9c47a49c56cd5";
  const font = join(generated, "wfc-browser-fonts", "modules", "🪞️vendor", "🔤️guestslim-typst-fonts.bin");
  const result = Bun.spawn({
    cmd: [process.execPath, join(import.meta.dir, "wfc-browser-local.ts"), "stage", retained, artifact.sha256,
      emitter, emitterSha256,
      font, "05c4bbb7d07a3ee0c77274d546a3a4c5942366ccbc82eedad18b4885aa21fc5a"],
    env: { ...process.env, SEMIO_PLUGIN_CATALOG: join(generated, "catalog"), SEMIO_NATIVE_TRANSPILE_BIN: transpiler, WFC_BROWSER_STAGE: `wfc-browser-${revision}` },
    stdin: "inherit", stdout: "inherit", stderr: "inherit",
  });
  process.exitCode = await result.exited;
}
