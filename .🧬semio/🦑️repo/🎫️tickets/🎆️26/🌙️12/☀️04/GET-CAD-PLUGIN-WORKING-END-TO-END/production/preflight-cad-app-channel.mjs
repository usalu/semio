/** 📡 Checks the renderer and guest app-channel source contract before native admission. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { posix, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const framework = "🧰️framework/🔨️modules/";
const os = "🧰️framework/🛍️products/💻️os/🔨️modules/";
const channel = os + "📡️spr/🧵️channel/";
const rendererAuthority = framework + "🧾️app-channel/🔢️request-sequence/🟦️.ts";
const directoryAuthority = framework + "📇️directory/🧬️schema/📂️document-open/🟦️.ts";
const paths = [
  os + "🧑‍💻dev/🔖️channel-version/📌️pin/🔣️.json",
  rendererAuthority,
  channel + "🦀️.rs",
  framework + "🪢️wire-contracts/🟦️.ts",
  channel + "📨️app-command/🦀️.rs",
  directoryAuthority,
];
const directoryVersionImport = posix.relative(posix.dirname(directoryAuthority), rendererAuthority);

const base = ["seq", "port", "expected_parent_document_id", "expected_base_revision", "checkpoint_id"];
const media30 = [...base, "variant", "window_id", "window_config_generation"];

function declaredVersion(text, expression) {
  const versions = [...text.matchAll(expression)];
  assert.equal(versions.length, 1, "Expected exactly one app-channel version declaration");
  return Number(versions[0][1]);
}

function roster(text, expression, fields) {
  const declarations = [...text.matchAll(expression)];
  assert.equal(declarations.length, 1, "Expected exactly one SubmitMediaExport declaration");
  return [...declarations[0][1].matchAll(fields)].map(match => match[1]);
}

export function inspectCadAppChannel(pin, renderer, guest, rendererWire, guestWire, documentOpen) {
  const version = JSON.parse(pin).channelVersion;
  assert.ok(Number.isSafeInteger(version) && version > 0, "Invalid canonical app-channel pin");
  const ts = declaredVersion(renderer, /^export const APP_CHANNEL_VERSION\s*=\s*(\d+)\s*;/gmu);
  const rs = declaredVersion(guest, /^pub const CHANNEL_VERSION\s*:\s*u32\s*=\s*(\d+)\s*;/gmu);
  const directoryDeclarations = [...documentOpen.matchAll(/^export const DOCUMENT_EXECUTION_PROTOCOL_APP_CHANNEL_VERSION_V1\s*=\s*([^;\n]+);/gmu)];
  const directoryValue = directoryDeclarations.length === 1 ? directoryDeclarations[0][1].trim() : "";
  const imports = [...documentOpen.matchAll(/^import\s+\{\s*APP_CHANNEL_VERSION\s*\}\s+from\s+(["'])([^"']+)\1\s*;/gmu)];
  const directoryDerived = directoryValue === "APP_CHANNEL_VERSION"
    && imports.length === 1 && imports[0][2] === directoryVersionImport;
  const directory = directoryDerived ? ts : /^\d+$/u.test(directoryValue) ? Number(directoryValue) : null;
  const rendererFields = roster(rendererWire, /readonly SubmitMediaExport\s*:\s*\{([^{}]*)\}/gu, /(?:^|;)\s*readonly\s+(\w+)\s*:/gu);
  const guestFields = roster(guestWire, /\bSubmitMediaExport\s*\{([^{}]*)\}/gu, /(?:^|,)\s*(\w+)\s*:/gu);
  const diagnostics = [];
  if (!directoryDerived) diagnostics.push("Document-open must derive app-channel version from the pinned renderer authority");
  if ([ts, rs, directory].some(actual => actual !== version)) {
    diagnostics.push(`App-channel version mismatch (pin ${version}, renderer ${ts}, guest ${rs}, directory ${directory})`);
  }
  if (JSON.stringify(rendererFields) !== JSON.stringify(guestFields)) diagnostics.push("SubmitMediaExport field mismatch between renderer and guest");
  if (version === 30 && [rendererFields, guestFields].some(fields => JSON.stringify(fields) !== JSON.stringify(media30))) {
    diagnostics.push("App-channel 30 requires the exact SubmitMediaExport field roster on both sides");
  }
  return { pin: version, renderer: ts, guest: rs, directory, rendererFields, guestFields, diagnostics };
}

/** 🗂️ Proves app-channel source identity on a retained checkout and compares its declared wire. */
export async function inspectCadAppChannelRoot(origin, source, digest) {
  const root = resolve(origin, source);
  const buffers = await Promise.all(paths.map(path => readFile(resolve(root, path))));
  if (digest) {
    const { checkoutSnapshotProvesV1, requireCheckoutSnapshotRootV1 } = await import("../../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts");
    assert.equal((await requireCheckoutSnapshotRootV1(root, origin)).digest, digest);
    const proof = await checkoutSnapshotProvesV1(root, paths.map((path, index) => [path, createHash("sha256").update(buffers[index]).digest("hex")]));
    assert.equal(proof.proved, paths.length, JSON.stringify(proof));
  }
  return { root, snapshotDigest: digest ?? null, ...inspectCadAppChannel(...buffers.map(buffer => buffer.toString("utf8"))) };
}

if (process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) {
  const [rootArg, digest, ...extra] = process.argv.slice(2);
  assert(rootArg && !extra.length && (rootArg === "." ? !digest : /^[0-9a-f]{64}$/u.test(digest ?? "")), "Use either . for live preflight, or a retained snapshot path and its full digest");
  const result = await inspectCadAppChannelRoot(process.cwd(), rootArg, digest);
  console.log(JSON.stringify(result));
  if (result.diagnostics.length) process.exitCode = 1;
}
