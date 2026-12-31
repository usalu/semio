/** 📦️ Adopts one verified ordinary-release browser binding into a private CAD instance. */
import { closeSync, existsSync, lstatSync, mkdirSync, openSync, realpathSync, renameSync, rmSync, rmdirSync, writeSync } from "node:fs";
import { artifactsStorageSchema } from "@semio-tech/repo-lib/artifacts";
import { dirname, isAbsolute, join, relative, resolve, sep } from "node:path";
import { pathToFileURL } from "node:url";
import { builtPluginModulesRootIn } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🟦️.ts";
import { componentModuleOwnerV1, MODULE_BRIDGE_FILE } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📦️deployment/🟦️.ts";
import { artifactFiles, readArtifactBytesV1, visitArtifactBytesV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts";
import { verifyBrowserReceiptV1, type BrowserReceiptIdentityV1, type BrowserReceiptV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧾️browser-receipt/🟦️.ts";
import { verifyOrdinaryBrowserBindingV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/👓️local-site/🟦️.ts";
import modelSchema from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/🧬️schema/🔣️.json" with { type: "json" };
import components from "./cad-release-components.json" with { type: "json" };
import { verifyCadPublishedModelV1 } from "./verify-cad-published-model.ts";

const marker = ".semio-artifact.json";
const pathLimit = artifactsStorageSchema.definitions.Protocol.const.maximumPathUnits;
const limit = 16 * 1024 ** 2;
const names = modelSchema.definitions.Protocol.const;
const decoder = new TextDecoder("utf-8", { fatal: true });

function requireDirectory(path: string) {
  if (!lstatSync(path).isDirectory() || realpathSync(path) !== path) throw Error(`Physical canonical directory required: ${path}`);
}

function within(root: string, path: string) {
  const part = relative(root, path);
  return part === "" || (!isAbsolute(part) && part !== ".." && !part.startsWith(".." + sep) && resolve(root, part) === path);
}

/** 📏️ Checks private destinations against the same UTF-16 ceiling as managed publication. */
export function requireCadBrowserCopyPathsV1(roots: readonly string[], paths: Iterable<string>) {
  const members = [...paths];
  for (const root of roots) {
    for (const path of [root, ...members.map(name => join(root, name))]) {
      if (path.length > pathLimit) throw Error(`Browser copy path exceeds ${pathLimit} UTF-16 code units: ${path}`);
    }
  }
}

async function copyRoster(files: ReadonlyMap<string, string>, destination: string) {
  for (const [name, path] of files) {
    const target = join(destination, name);
    mkdirSync(dirname(target), { recursive: true });
    const output = openSync(target, "wx");
    try {
      await visitArtifactBytesV1(path, () => {}, bytes => {
        let written = 0;
        while (written < bytes.length) {
          const count = writeSync(output, bytes, written, bytes.length - written);
          if (count === 0) throw Error(`Incomplete private artifact: ${name}`);
          written += count;
        }
      });
    } finally { closeSync(output); }
  }
}

/** 🧾️ Verifies the complete receipt before returning observations safe to bind to the model. */
export async function inspectCadBrowserModuleV1(directory: string, receipt: unknown, identity: BrowserReceiptIdentityV1, base: string, published: boolean) {
  requireDirectory(directory);
  const files = artifactFiles(directory);
  if (published) files.delete(marker);
  else if (files.has(marker)) throw Error("Private browser module has a managed owner marker");
  if (!await verifyBrowserReceiptV1(files, receipt, identity)) throw Error("Browser module roster or receipt identity differs");
  const checked = receipt as BrowserReceiptV1;
  for (const name of [base + ".core.wasm", base + ".js", MODULE_BRIDGE_FILE]) {
    if (!checked.files.some(row => row.path === name && row.bytes > 0)) throw Error(`Required browser module artifact is absent: ${name}`);
  }
  return { files, cores: checked.files.filter(row => row.path.startsWith(base + ".core") && row.path.endsWith(".wasm")) };
}

/** 🎟️ Binds managed release browser bytes to one verified immutable CAD model. */
export async function verifyCadPublishedBrowserV1(workspace: string, id: string, cut: string, cutDigest: string, lock: string, exportedModel?: string) {
  const model = await verifyCadPublishedModelV1(workspace, id, cut, cutDigest, lock, undefined, true, exportedModel);
  const { evidence, recheckHead } = model;
  if (!evidence || !recheckHead) throw Error("Verified model observations required");
  const component = components[id as keyof typeof components];
  const base = component.package.replaceAll("-", "_");
  const identity = { owner: componentModuleOwnerV1(component.owner + "/📦️packages/🦀️rust"), plugin: id, package: component.package,
    profile: "release", sourceTreeDigest: model.sourceTreeDigest, provenanceSha256: model.provenanceSha256, sourceCutDigest: null } as const;
  const publishedRoot = builtPluginModulesRootIn(workspace, "release");
  const source = join(publishedRoot, component.directory);
  const proof = join(publishedRoot, ".r", component.directory);
  requireDirectory(proof);
  const proofFiles = artifactFiles(proof);
  proofFiles.delete(marker);
  const receiptPath = proofFiles.get("receipt.json");
  if (proofFiles.size !== 1 || !receiptPath) throw Error("Exact ordinary browser receipt directory required");
  const receiptBytes = Buffer.from(await readArtifactBytesV1(receiptPath, limit));
  const receipt: unknown = JSON.parse(decoder.decode(receiptBytes));
  const check = async (directory: string, published: boolean) => {
    const { files, cores } = await inspectCadBrowserModuleV1(directory, receipt, identity, base, published);
    const read = (name: string) => {
      const file = files.get(name);
      if (!file) throw Error(`Missing browser evidence: ${name}`);
      return readArtifactBytesV1(file, limit);
    };
    verifyOrdinaryBrowserBindingV1({ ...evidence, pluginId: id, rawComponentSha256: model.sha256, base },
      { root: directory, receipt: await read(names.receipt), sources: await read(names.sources), descriptor: await read(names.descriptor), pack: await read(names.descriptorPack) },
      JSON.parse(decoder.decode(await read("🧾️transpile.json"))), cores);
    return { files, cores };
  };
  const recheck = async () => {
    recheckHead();
    if (!receiptBytes.equals(await readArtifactBytesV1(receiptPath, limit))) throw Error("Browser receipt changed during verification");
  };
  const observed = await check(source, true);
  await recheck();
  return { ...observed, model, component, publishedRoot, check, recheck };
}

async function adopt(workspace: string, id: string, cut: string, cutDigest: string, lock: string, instance: string) {
  const { files, model, component, publishedRoot, check, recheck } = await verifyCadPublishedBrowserV1(workspace, id, cut, cutDigest, lock);
  const privateRoot = resolve(instance);
  requireDirectory(privateRoot);
  if (privateRoot === workspace || within(model.snapshot, privateRoot) || within(publishedRoot, privateRoot)) throw Error("Isolated private instance required");
  const modules = join(privateRoot, "modules");
  const destination = join(modules, component.directory);
  const guard = join(modules, ".a" + Object.keys(components).indexOf(id));
  const scratch = join(guard, "m");
  requireCadBrowserCopyPathsV1([destination, scratch], files.keys());
  if (!existsSync(modules)) mkdirSync(modules);
  requireDirectory(modules);
  mkdirSync(guard);
  try {
    if (lstatSync(destination, { throwIfNoEntry: false })) {
      await check(destination, false);
      await recheck();
    } else {
      mkdirSync(scratch);
      try {
        await copyRoster(files, scratch);
        await check(scratch, false);
        await recheck();
        if (lstatSync(destination, { throwIfNoEntry: false })) throw Error("Private destination appeared during adoption");
        renameSync(scratch, destination);
      } finally { rmSync(scratch, { recursive: true, force: true }); }
    }
    return { componentId: id, generation: model.generation, destination, files: files.size };
  } finally { rmdirSync(guard); }
}

if (process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) {
  const [id, cut, digest, lock, instance, extra] = process.argv.slice(2);
  if (!id || !cut || !digest || !lock || !instance || extra !== undefined) throw Error("Usage: adopt-cad-browser-module.ts <component-id> <cut-root> <cut-sha> <lock-sha> <private-instance>");
  console.log(JSON.stringify(await adopt(process.cwd(), id, cut, digest, lock, instance)));
}
