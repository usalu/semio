import {existsSync,lstatSync,mkdirSync,readFileSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {randomUUID} from "node:crypto";
import {join} from "node:path";

export const ACTIVATION_RECEIPT_FILE = "🔣️receipt.json";
export const PLAYGROUND_SESSION_ARTIFACT_KEY = "🎮️playground-session/🟦️.ts";
export const PLAYGROUND_SESSION_OUTPUT_ROOT_ENV = "SEMIO_PLAYGROUND_SESSION_OUTPUT_ROOT";
export const PLAYGROUND_SESSION_VITE_SPECIFIER = "virtual:semio-playground-session";

/** 🎮️ Resolves one semantic session source below an explicit generated-output root. */
export function playgroundSessionOutputPath(outputRoot: string): string {
  return join(outputRoot, ...PLAYGROUND_SESSION_ARTIFACT_KEY.split("/"));
}

/** 🎮️ Resolves one variant source below an explicit staging root. */
export function playgroundSessionStagedOutputPath(stagingRoot: string, variant: string): string {
  return playgroundSessionOutputPath(join(stagingRoot, variant));
}

/** 🎮️ Gives Vite and native tests the same pure virtual-session alias. */
export function playgroundSessionViteAlias(stagingRoot: string, variant: string): { readonly find: string; readonly replacement: string } {
  return { find: PLAYGROUND_SESSION_VITE_SPECIFIER, replacement: playgroundSessionStagedOutputPath(stagingRoot, variant) };
}

export type ActivationArtifact = { readonly pluginId: string; readonly artifactSha256: string; readonly sourceContentSha256?: string };
export type ActivationReceipt = {
  readonly schema: "semio.dev.activation/v1";
  readonly variant: string;
  readonly profile: "prototype" | "release";
  readonly plugins: readonly (ActivationArtifact & { readonly rebuiltAt: number })[];
};

export const activationIdentityV1 = /^[a-z0-9]+(?:-[a-z0-9]+)*$/;
const keys = (value: unknown, expected: readonly string[]): value is Record<string, unknown> => value !== null && typeof value === "object" && !Array.isArray(value) && Object.keys(value).sort().join() === [...expected].sort().join();

/** 🧾️ Validates the completed runtime receipt defined by {@link ./🧬️schema/🔣️.json} `#/$defs/DevActivationV1`. */
export function parseActivationReceipt(value: unknown): ActivationReceipt {
  if (!keys(value, ["schema", "variant", "profile", "plugins"]) || value.schema !== "semio.dev.activation/v1" || typeof value.variant !== "string" || !activationIdentityV1.test(value.variant) || !["prototype", "release"].includes(String(value.profile)) || !Array.isArray(value.plugins)) throw new Error("Invalid activation receipt");
  const seen = new Set<string>();
  for (const row of value.plugins) {
    const rowKeys = Object.keys(row as object).sort().join();
    if ((rowKeys !== "artifactSha256,pluginId,rebuiltAt" && rowKeys !== "artifactSha256,pluginId,rebuiltAt,sourceContentSha256") || typeof (row as any).pluginId !== "string" || !activationIdentityV1.test((row as any).pluginId) || typeof (row as any).artifactSha256 !== "string" || !/^[a-f0-9]{64}$/.test((row as any).artifactSha256) || !Number.isSafeInteger((row as any).rebuiltAt) || Number((row as any).rebuiltAt) < 1 || ((row as any).sourceContentSha256 !== undefined && (typeof (row as any).sourceContentSha256 !== "string" || !/^[a-f0-9]{64}$/.test((row as any).sourceContentSha256)))) throw new Error("Invalid activation plugin");
    if (seen.has(row.pluginId)) throw new Error(`Duplicate activation plugin: ${row.pluginId}`);
    seen.add(row.pluginId);
  }
  return value as unknown as ActivationReceipt;
}

/** 🕰️ Keeps warm activations unchanged and advances changed content despite clock rollback. */
export function nextActivationReceipt(variant: string, profile: "prototype" | "release", completed: readonly ActivationArtifact[], previous?: ActivationReceipt, now = Date.now()): ActivationReceipt {
  if (previous) parseActivationReceipt(previous);
  if (previous && (previous.variant !== variant || previous.profile !== profile)) throw new Error("Activation receipt identity mismatch");
  if (!Number.isSafeInteger(now)) throw new Error("Invalid activation clock");
  const prior = new Map(previous?.plugins.map((row) => [row.pluginId, row]));
  const timestamp = Math.max(now, 1, ...[...prior.values()].map((row) => row.rebuiltAt + 1));
  return parseActivationReceipt({ schema: "semio.dev.activation/v1", variant, profile, plugins: [...completed].sort((a, b) => a.pluginId < b.pluginId ? -1 : a.pluginId > b.pluginId ? 1 : 0).map((row) => {
    const previous = prior.get(row.pluginId);
    const same = previous?.artifactSha256 === row.artifactSha256 && previous?.sourceContentSha256 === row.sourceContentSha256;
    const plugin: Record<string, unknown> = { pluginId: row.pluginId, artifactSha256: row.artifactSha256, rebuiltAt: same ? previous!.rebuiltAt : timestamp };
    if (row.sourceContentSha256) plugin.sourceContentSha256 = row.sourceContentSha256;
    return plugin;
  }) });
}

/** 📖️ Reads only explicit activation completion, never the existence or mtime of cached outputs. */
export function readActivationReceipt(directory: string): ActivationReceipt {
  return parseActivationReceipt(JSON.parse(readFileSync(join(directory, ACTIVATION_RECEIPT_FILE), "utf8")));
}

/** 📬️ Atomically announces completed preparation without rewriting a warm receipt. */
export function publishActivationReceipt(directory: string, receipt: ActivationReceipt): boolean {
  const text = JSON.stringify(parseActivationReceipt(receipt)) + "\n", destination = join(directory, ACTIVATION_RECEIPT_FILE);
  if (existsSync(destination)) {
    if (lstatSync(destination).isSymbolicLink()) throw new Error("Invalid activation receipt path");
    const previous = readActivationReceipt(directory);
    if (previous.variant !== receipt.variant || previous.profile !== receipt.profile) throw new Error("Activation receipt identity mismatch");
    if (JSON.stringify(previous) + "\n" === text) return false;
  }
  mkdirSync(directory, { recursive: true });
  const temporary = join(directory, `.receipt-${randomUUID()}.stage`);
  try { writeFileSync(temporary, text, { flag: "wx" }); renameSync(temporary, destination); }
  finally { rmSync(temporary, { force: true }); }
  return true;
}

