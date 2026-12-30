/** 🔏️ Verifies the native compiler custody of one CAD release component. */
import { createHash } from "node:crypto";
import { createReadStream, lstatSync, readFileSync } from "node:fs";
import { basename, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { decodeCargoProvenanceV1 } from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts";
import components from "./cad-release-components.json" with { type: "json" };

const digestPattern = /^[0-9a-f]{64}$/u;
const target = "wasm32-wasip2";
const magic = "0061736d0d000100";

function requirePhysicalFile(path: string) {
  const stat = lstatSync(path);
  if (!stat.isFile() || stat.size === 0) throw Error(`Physical nonempty file required: ${path}`);
}

async function digestFile(path: string) {
  requirePhysicalFile(path);
  const hash = createHash("sha256");
  let header = Buffer.alloc(0);
  for await (const chunk of createReadStream(path)) {
    hash.update(chunk);
    if (header.length < 8) header = Buffer.concat([header, chunk.subarray(0, 8 - header.length)]);
  }
  return { sha256: hash.digest("hex"), header: header.toString("hex") };
}

function optionValues(args: readonly string[], names: readonly string[]) {
  return args.flatMap((word, i) => names.flatMap(name => {
    if (word === name) return [args[i + 1]];
    if (word.startsWith(name + "=")) return [word.slice(name.length + 1)];
    return [];
  }));
}

function requireInvocation(args: unknown, root: string, manifest: string, packageName: string, checkProfile: boolean) {
  if (!Array.isArray(args) || args.some(word => typeof word !== "string")) throw Error("Cargo arguments missing");
  const head = args.includes("--") ? args.slice(0, args.indexOf("--")) : args;
  const manifests = optionValues(head, ["--manifest-path"]), targets = optionValues(head, ["--target"]);
  const packages = optionValues(head, ["-p", "--package"]), profiles = optionValues(head, ["--profile"]);
  if (head[0] !== "build" || !head.includes("--locked") || manifests.length !== 1
    || !manifests[0] || resolve(root, manifests[0]) !== manifest || targets.length !== 1 || targets[0] !== target
    || packages.length !== 1 || packages[0] !== packageName
    || checkProfile && !(profiles.length === 1 && profiles[0] === "release" || profiles.length === 0 && head.includes("--release"))) {
    throw Error("Cargo invocation is not the selected locked WASI release build");
  }
}

/** 🧬️ Verifies one capture against its authoritative component roster and caller-pinned lock digest. */
export async function verifyCadNativeCaptureV1(root: string, capturePath: string, componentId: string, lockSha256: string) {
  if (!Object.hasOwn(components, componentId) || !digestPattern.test(lockSha256)) throw Error("Known component and SHA-256 lock pin required");
  const component = components[componentId as keyof typeof components];
  const manifest = resolve(root, component.owner, "📦️packages/🦀️rust/Cargo.toml");
  const lock = resolve(root, componentId === "cad" ? "🌎️hub/Cargo.lock" : join(component.owner, "../Cargo.lock"));
  const captureFile = resolve(root, capturePath);
  requirePhysicalFile(captureFile);
  const capture = JSON.parse(readFileSync(captureFile, "utf8"));
  if (capture?.schema !== "semio.cargo.capture/v1" || capture.version !== 1 || capture.exit?.status !== 0 || capture.exit.signal !== null
    || capture.observation?.version !== 1 || !Number.isSafeInteger(capture.observation.units) || capture.observation.units < 1
    || typeof capture.sourceRoot !== "string" || resolve(root, capture.sourceRoot) !== root
    || typeof capture.receipt?.path !== "string" || !capture.receipt.path || typeof capture.receipt.sha256 !== "string" || !digestPattern.test(capture.receipt.sha256)) {
    throw Error("Successful observed managed Cargo capture required");
  }
  requireInvocation(capture.command, root, manifest, component.package, false);
  const receiptPath = resolve(root, capture.receipt.path);
  requirePhysicalFile(receiptPath);
  const receiptBytes = readFileSync(receiptPath);
  const receiptSha256 = createHash("sha256").update(receiptBytes).digest("hex");
  if (receiptSha256 !== capture.receipt.sha256) throw Error("Cargo receipt SHA-256 mismatch");
  const receipt = decodeCargoProvenanceV1(new TextDecoder("utf-8", { fatal: true }).decode(receiptBytes));
  if (receipt.status !== 0 || receipt.cancelled || resolve(root, receipt.manifest) !== manifest || receipt.units.length !== capture.observation.units) {
    throw Error("Cargo provenance does not match the completed capture");
  }
  requireInvocation(receipt.args, resolve(root, receipt.cwd), manifest, component.package, true);
  const locks = receipt.invocationInputs.filter(row => resolve(receipt.cwd, row.path) === lock);
  if (locks.length !== 1 || locks[0]?.sha256 !== lockSha256 || (await digestFile(lock)).sha256 !== lockSha256) {
    throw Error("Cargo invocation, pinned and live lock digests disagree");
  }
  const name = component.package.replaceAll("-", "_");
  const units = receipt.units.filter(unit => {
    const message = unit.message;
    const cargoTarget = message.target as { name?: unknown; crate_types?: unknown; kind?: unknown } | null;
    return typeof message.manifest_path === "string" && resolve(receipt.cwd, message.manifest_path) === manifest
      && (cargoTarget?.name === name || cargoTarget?.name === component.package)
      && [cargoTarget?.crate_types, cargoTarget?.kind].some(types => Array.isArray(types) && types.includes("cdylib"));
  });
  const artifacts = units.flatMap(unit => unit.artifacts).filter(row => {
    const parts = row.path.replaceAll("\\", "/").split("/");
    return basename(row.path) === name + ".wasm" && parts.at(-2) === "release" && parts.at(-3) === target;
  });
  if (artifacts.length !== 1 || !artifacts[0]?.sha256) throw Error("One primary WASI release artifact with its digest is required");
  const artifact = resolve(receipt.cwd, artifacts[0].path);
  const raw = await digestFile(artifact);
  if (raw.sha256 !== artifacts[0].sha256) throw Error("Raw component SHA-256 mismatch");
  if (raw.header !== magic) throw Error("Raw artifact is not a WebAssembly component");
  return { componentId, artifact, sha256: raw.sha256, receipt: receiptPath, receiptSha256, lock, lockSha256 };
}

if (process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) {
  const [capture, componentId, lockSha256, extra] = process.argv.slice(2);
  if (!capture || !componentId || !lockSha256 || extra !== undefined) throw Error("Usage: verify-cad-native-capture.ts <capture> <component-id> <locked-sha>");
  console.log(JSON.stringify(await verifyCadNativeCaptureV1(process.cwd(), capture, componentId, lockSha256)));
}
