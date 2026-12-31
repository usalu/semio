/** 📋️ Collects independent native model and browser identities for CAD qualification. */
import { createHash } from "node:crypto";
import { readFile, realpath } from "node:fs/promises";
import { basename, dirname, join, relative, resolve, sep } from "node:path";
import { pathToFileURL } from "node:url";
import { validateJsonSchemaSubset } from "../../../../../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import { verifyCadPublishedBrowserV1 } from "./adopt-cad-browser-module.ts";
import { publishQualificationReceipt } from "./cad-qualification-receipt.mjs";
import { cadNativeLockPathV1, verifyCadPublishedModelV1 } from "./verify-cad-published-model.ts";
import components from "./cad-release-components.json" with { type: "json" };
import schema from "./cad-native-roster.schema.json" with { type: "json" };

type ComponentId = keyof typeof components;
type Core = Readonly<{ path: string; bytes: number; sha256: string }>;
type Binding = Readonly<{ pluginId: string; lockSha256: string; componentReceiptSha256: string; rawComponentSha256: string; cores: readonly Core[] }>;
const ids = Object.keys(components) as ComponentId[];

/** 📋️ Produces the exact schema-checked roster in stable CAD component order. */
export function createCadNativeRosterV1(sourceCutSha256: string, rows: readonly Binding[]) {
  const byId = new Map(rows.map(row => [row.pluginId, row]));
  if (rows.length !== ids.length || byId.size !== ids.length) throw Error("Exact five-component CAD roster required");
  const result = { version: 1, sourceCutSha256, components: ids.map(pluginId => {
    const row = byId.get(pluginId);
    if (!row) throw Error(`Missing CAD binding ${pluginId}`);
    const base = components[pluginId].package.replaceAll("-", "_");
    const pattern = new RegExp("^" + base + "\\.core[0-9]*\\.wasm$", "u");
    const cores = [...row.cores].sort((a, b) => a.path < b.path ? -1 : a.path > b.path ? 1 : 0);
    if (cores.some(core => !pattern.test(core.path) || !Number.isSafeInteger(core.bytes)) ||
        new Set(cores.map(core => core.path)).size !== cores.length ||
        !cores.some(core => core.path === base + ".core.wasm")) throw Error(`Invalid browser core roster for ${pluginId}`);
    return { ...row, cores };
  }) };
  if (validateJsonSchemaSubset(schema, result).length) throw Error("CAD native roster does not match its schema");
  return result;
}

/** 🔏️ Measures every declared browser core after verifying its exact frozen model and receipts. */
export async function collectCadNativeRosterV1(workspace: string, cut: string, digest: string, exports: ReadonlyMap<ComponentId, string>, rawExport?: string) {
  const raw = rawExport === undefined ? undefined
    : await (await import("./verify-cad-raw-browser-export.ts")).openCadRawBrowserExportV1(workspace, rawExport);
  const bindings = [];
  for (const pluginId of ids) {
    const lockSha256 = createHash("sha256").update(await readFile(resolve(cut, cadNativeLockPathV1(pluginId)))).digest("hex");
    const exportedModel = exports.get(pluginId);
    let binding;
    if (raw) {
      const model = await verifyCadPublishedModelV1(workspace, pluginId, cut, digest, lockSha256, undefined, true, exportedModel);
      const { evidence, recheckHead } = model;
      if (!evidence || !recheckHead) throw Error(`Missing frozen model evidence for ${pluginId}`);
      binding = { model, cores: await raw.readComponent({ ...model, evidence }), recheck: recheckHead };
    } else {
      binding = await verifyCadPublishedBrowserV1(workspace, pluginId, cut, digest, lockSha256, exportedModel);
    }
    const { model, cores, recheck } = binding;
    bindings.push({ row: {
      pluginId, lockSha256, componentReceiptSha256: model.receiptSha256, rawComponentSha256: model.sha256,
      cores: cores.map(({ path, bytes, sha256 }) => ({ path, bytes, sha256 })),
    }, recheck });
  }
  for (const { recheck } of bindings) await recheck();
  await raw?.recheck();
  return createCadNativeRosterV1(digest, bindings.map(({ row }) => row));
}

if (process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) {
  const [cut, digest, target, ...flags] = process.argv.slice(2);
  if (!cut || !target || !/^[0-9a-f]{64}$/u.test(digest ?? "")) throw Error("Usage: collect-cad-native-roster.ts <cut-root> <cut-sha> <new-roster-path> [--raw-export=<directory>] [--exported-model=<component-id>=<directory> ...]");
  const exports = new Map<ComponentId, string>();
  let rawExport: string | undefined;
  for (const flag of flags) {
    if (flag.startsWith("--raw-export=") && rawExport === undefined) {
      rawExport = flag.slice("--raw-export=".length);
      if (!rawExport) throw Error("Raw browser export directory required");
      continue;
    }
    const match = /^--exported-model=([^=]+)=(.+)$/u.exec(flag);
    const id = match?.[1] as ComponentId;
    if (!match || !Object.hasOwn(components, id) || exports.has(id)) throw Error("Invalid exported CAD model argument");
    exports.set(id, match[2]!);
  }
  const generated = await realpath(join(import.meta.dir, "../🗑️generated"));
  const actualParent = await realpath(dirname(resolve(target)));
  const distance = relative(generated, actualParent);
  const output = join(actualParent, basename(target));
  if (distance === ".." || distance.startsWith(".." + sep) || resolve(generated, distance) !== actualParent || output.length > 256) {
    throw Error("Use a new roster path under the ticket generated folder");
  }
  const roster = await collectCadNativeRosterV1(process.cwd(), resolve(cut), digest!, exports, rawExport);
  await publishQualificationReceipt(output, roster);
  console.log("Verified CAD native roster", output);
}
