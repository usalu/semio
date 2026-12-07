import type {SourceCutProductIdentityV1} from "../📂️paths/📸️source-cut/🟦️.ts";
/** 🪪️ Private development serve instances: every agent leases its own serve of one variant and profile (own port, activation receipt, module root, extension root), and a rebuild stages exactly one component into exactly one instance, so the instance's activation watcher reloads only that component and no other agent's server observes anything.
 * @see ./🧬️schema/🔣️.json
 * @see ../../🔌️vite-plugins/🚀️activation-vite-plugin/🏭️runtime/🟦️.ts */
import { createHash, randomUUID } from "node:crypto";
import { constants as fsConstants, cpSync, existsSync, lstatSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, renameSync, rmSync, rmdirSync, writeFileSync } from "node:fs";
import { cp, readdir } from "node:fs/promises";
import { createServer } from "node:net";
import { dirname, isAbsolute, join, relative, resolve, sep, type PlatformPath } from "node:path";
import * as hostPath from "node:path";
import { MODULE_BRIDGE_FILE } from "@semio-tech/plugin-registry/deployment";
import { validateJsonSchemaSubset } from "../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import { processPidExistsV1 } from "../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import { ACTIVATION_RECEIPT_FILE, nextActivationReceipt, publishActivationReceipt, readActivationReceipt, type ActivationReceipt } from "../🟦️.ts";
import { browserProductRootsV1, type BrowserProductModeV1 } from "../📂️paths/🟦️.ts";
import { activationArtifactDigestV1, activationComponentDigestV1, activationFilesDigest } from "../🔖️identity/🟦️.ts";
import { artifactFiles } from "../../../🔌️plugin/📦️packages/🦀️rust/🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts";
import { PREVIEW2_VENDOR_RELATIVE } from "../../../🔌️plugin/🌐️browser-bundle/🕸️imports/🟦️.ts";
import { MODULE_SHARD_DIRECTORY } from "../../../🔌️plugin/📇️registry/📦️deployment/🟦️.ts";
import { FONT_ASSET } from "../../../../../../🔨️modules/🖼️canvas/🔤️fonts/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };

/** 📐️ The closed layout policy of every instance. */
export const SERVE_INSTANCE_POLICY_V1 = schema.definitions.Policy.const;

/** 🗂️ Where one instance keeps its own state. */
export type ServeInstanceLayoutV1 = Readonly<{ owner: string; ownerKey: string; variant: string; profile: BrowserProductModeV1; root: string; lease: string; modules: string; activation: string; extensions: string }>;
/** 🔐️ The lease of one live instance. */
export type ServeInstanceLeaseV1 = Readonly<{ version: 1; owner: string; variant: string; profile: BrowserProductModeV1; pid: number; port: number; origin: string; state: "starting" | "serving"; startedAtMs: number }>;
/** 🧱️ The roots a Vite config serves from when it runs inside an instance. */
export type ServeInstanceRootsV1 = Readonly<{ moduleRoot: string; activationRoot: string; extensionsRoot: string }>;
/** 🔁️ What staging one component into an instance did. */
export type ServeInstanceStageV1 = Readonly<{ pluginId: string; changed: boolean; artifactSha256: string }>;

/** 🔑️ The bounded, path-safe key of an owner (an agent session id). */
export function serveInstanceOwnerKeyV1(owner: string): string {
  return createHash("sha256").update(owner).digest("hex").slice(0, SERVE_INSTANCE_POLICY_V1.ownerKeyLength);
}

/** 💾️ Names isolated local-only documents under the actual persistent state owner with storage-path headroom. */
export function serveInstanceDataDirectoryV1(dataRoot: string, layout: Pick<ServeInstanceLayoutV1, "owner" | "variant" | "profile">, path: Pick<PlatformPath, "join" | "isAbsolute"> = hostPath): string {
  if (!path.isAbsolute(dataRoot)) throw Error("Absolute persistent development data root required");
  const policy = schema.definitions.DataPolicy.const;
  const key = createHash("sha256").update(JSON.stringify([layout.owner, layout.variant, layout.profile])).digest("hex").slice(0, policy.identityLength);
  const directory = path.join(dataRoot, policy.directory, key), eventual = directory + policy.documentSuffix;
  if (eventual.length > policy.maximumPathLength || Buffer.byteLength(eventual, "utf8") > policy.maximumPathLength) throw Error("Serve data root cannot fit local document storage");
  return directory;
}

/** 🎛️ Uses owned data only for an unconfigured local prototype serve. */
export function serveInstanceNeedsLocalDataV1(input: Readonly<{ profile: BrowserProductModeV1; connected: boolean; dataDir: string | undefined; localOnly: boolean; hubUrl: string | undefined }>): boolean {
  return input.profile === "prototype" && !input.connected && input.dataDir === undefined && (input.localOnly || !input.hubUrl);
}

/** 🗂️ The layout of the instance that `owner` serves `variant` in `profile` from, next to the shared runtime root. */
export function serveInstanceLayoutV1(workspace: string, owner: string, variant: string, profile: BrowserProductModeV1, sourceCut?: SourceCutProductIdentityV1): ServeInstanceLayoutV1 {
  if (!/^[A-Za-z0-9._:-]{1,128}$/u.test(owner) || !/^[a-z0-9][a-z0-9-]{0,63}$/u.test(variant)) throw Error("Serve instance requires a bounded owner and variant identity");
  const ownerKey = serveInstanceOwnerKeyV1(owner), root = join(dirname(browserProductRootsV1(workspace, profile, sourceCut).runtime), SERVE_INSTANCE_POLICY_V1.directory, ownerKey, variant);
  if (root.length > SERVE_INSTANCE_POLICY_V1.maximumRootLength) throw Error("Serve instance root exceeds its path bound");
  const at = (name: string) => join(root, name);
  return Object.freeze({ owner, ownerKey, variant, profile, root, lease: at(SERVE_INSTANCE_POLICY_V1.lease), modules: at(SERVE_INSTANCE_POLICY_V1.modules), activation: at(SERVE_INSTANCE_POLICY_V1.activation), extensions: at(SERVE_INSTANCE_POLICY_V1.extensions) });
}

/** 🛂️ Admits a lease record, refusing every field outside the schema. */
export function parseServeInstanceLeaseV1(value: unknown): ServeInstanceLeaseV1 {
  const errors = validateJsonSchemaSubset({ $ref: "#/definitions/Lease" }, value, schema);
  if (errors.length > 0) throw Error(`Invalid serve instance lease: ${String(errors[0]).slice(0, 300)}`);
  return Object.freeze(value as ServeInstanceLeaseV1);
}

/** 📖️ The lease of an instance, or `undefined` when none is recorded or it is unreadable. */
export function readServeInstanceLeaseV1(layout: ServeInstanceLayoutV1): ServeInstanceLeaseV1 | undefined {
  try { return parseServeInstanceLeaseV1(JSON.parse(readFileSync(layout.lease, "utf8"))); } catch { return undefined; }
}

/** 🔐️ Claims the instance for `lease.pid`: exactly one live process holds an instance; a dead holder's lease is taken over, a live one is returned as `running` so its owner reuses its own server. */
export function claimServeInstanceV1(layout: ServeInstanceLayoutV1, lease: ServeInstanceLeaseV1, alive: (pid: number) => boolean = processPidExistsV1): Readonly<{ role: "holder" }> | Readonly<{ role: "running"; lease: ServeInstanceLeaseV1 }> {
  const text = JSON.stringify(parseServeInstanceLeaseV1(lease)) + "\n";
  mkdirSync(layout.root, { recursive: true });
  for (let attempt = 0; attempt < 8; attempt++) {
    try { writeFileSync(layout.lease, text, { flag: "wx" }); return { role: "holder" }; }
    catch (error) { if ((error as NodeJS.ErrnoException).code !== "EEXIST") throw error; }
    const existing = readServeInstanceLeaseV1(layout);
    if (existing !== undefined && existing.pid !== lease.pid && alive(existing.pid)) return { role: "running", lease: existing };
    rmSync(layout.lease, { force: true });
  }
  throw Error("Serve instance lease is contended");
}

/** 📣️ Atomically replaces the holder's own lease (for example `starting` → `serving`); refuses when another process holds it. */
export function publishServeInstanceLeaseV1(layout: ServeInstanceLayoutV1, lease: ServeInstanceLeaseV1): void {
  const held = readServeInstanceLeaseV1(layout);
  if (held === undefined || held.pid !== lease.pid) throw Error("Serve instance lease is not held by this process");
  const temporary = `${layout.lease}.${randomUUID()}.stage`;
  try { writeFileSync(temporary, JSON.stringify(parseServeInstanceLeaseV1(lease)) + "\n", { flag: "wx" }); renameSync(temporary, layout.lease); } finally { rmSync(temporary, { force: true }); }
}

/** 🔓️ Releases the lease when `pid` holds it. */
export function releaseServeInstanceV1(layout: ServeInstanceLayoutV1, pid: number): void {
  if (readServeInstanceLeaseV1(layout)?.pid === pid) rmSync(layout.lease, { force: true });
}

/** 📋️ Every live instance of one profile and product scope, across owners and variants. */
export function listServeInstancesV1(workspace: string, profile: BrowserProductModeV1, alive: (pid: number) => boolean = processPidExistsV1, sourceCut?: SourceCutProductIdentityV1): readonly ServeInstanceLeaseV1[] {
  const base = join(dirname(browserProductRootsV1(workspace, profile, sourceCut).runtime), SERVE_INSTANCE_POLICY_V1.directory), found: ServeInstanceLeaseV1[] = [];
  if (!existsSync(base)) return found;
  for (const ownerKey of readdirSync(base)) for (const variant of existsSync(join(base, ownerKey)) ? readdirSync(join(base, ownerKey)) : []) {
    try { const lease = parseServeInstanceLeaseV1(JSON.parse(readFileSync(join(base, ownerKey, variant, SERVE_INSTANCE_POLICY_V1.lease), "utf8"))); if (alive(lease.pid)) found.push(lease); } catch { void 0; }
  }
  return found.sort((a, b) => a.owner.localeCompare(b.owner) || a.variant.localeCompare(b.variant));
}

/** 🔢️ A free loopback port chosen by the operating system, so no instance ever takes a catalog port or another instance's port. */
export function allocateServeInstancePortV1(host = "127.0.0.1"): Promise<number> {
  return new Promise((resolvePort, reject) => {
    const server = createServer();
    server.once("error", reject);
    server.listen(0, host, () => { const address = server.address(); server.close(() => typeof address === "object" && address !== null ? resolvePort(address.port) : reject(Error("No loopback port"))); });
  });
}

/** 🌍️ The environment that puts a Vite config inside an instance. */
export function serveInstanceEnvironmentV1(layout: ServeInstanceLayoutV1): Readonly<Record<string, string>> {
  return { [SERVE_INSTANCE_POLICY_V1.environment]: layout.root };
}

/** 🧱️ The instance roots named by the environment, or `undefined` outside an instance; a root outside the products partition is refused. */
export function serveInstanceRootsV1(workspace: string, profile: BrowserProductModeV1, environment: Readonly<Record<string, string | undefined>> = process.env, sourceCut?: SourceCutProductIdentityV1): ServeInstanceRootsV1 | undefined {
  const root = environment[SERVE_INSTANCE_POLICY_V1.environment];
  if (root === undefined || root === "") return undefined;
  const base = join(dirname(browserProductRootsV1(workspace, profile, sourceCut).runtime), SERVE_INSTANCE_POLICY_V1.directory), inside = relative(base, root);
  if (!isAbsolute(root) || resolve(root) !== root || inside === "" || inside.startsWith("..") || isAbsolute(inside) || inside.split(sep).length !== 2) throw Error("Serve instance root must lie inside the instances partition of its profile");
  const at = (name: string) => join(root, name);
  return Object.freeze({ moduleRoot: at(SERVE_INSTANCE_POLICY_V1.modules), activationRoot: at(SERVE_INSTANCE_POLICY_V1.activation), extensionsRoot: at(SERVE_INSTANCE_POLICY_V1.extensions) });
}

function replaceDirectory(stage: string, destination: string, publish?: () => void): void {
  const replacing = existsSync(destination), container = replacing ? mkdtempSync(dirname(destination) + sep) : undefined, retired = container === undefined ? undefined : join(container, "p");
  try {
    if (retired) renameSync(destination, retired);
    try {
      renameSync(stage, destination);
      try { publish?.(); }
      catch (error) { renameSync(destination, stage); throw error; }
    } catch (error) {
      if (retired) renameSync(retired, destination);
      throw error;
    }
    if (retired) rmSync(retired, { recursive: true, force: true });
  } finally { if (container) try { rmdirSync(container); } catch (error) { if ((error as NodeJS.ErrnoException).code !== "ENOTEMPTY") throw error; } }
}

function swapIn(source: string, destination: string): void {
  mkdirSync(dirname(destination), { recursive: true });
  if (!lstatSync(source).isDirectory()) throw Error("Physical source directory required");
  const stage = mkdtempSync(join(dirname(destination), ".s"));
  try {
    for (const name of readdirSync(source)) cpSync(join(source, name), join(stage, name), { recursive: true, mode: fsConstants.COPYFILE_FICLONE, errorOnExist: true, force: false, verbatimSymlinks: true });
    replaceDirectory(stage, destination);
  } finally { rmSync(stage, { recursive: true, force: true }); }
}

/** 🔁️ Stages one built component into one instance: its module directory is cloned copy-on-write and swapped in atomically, and only that component's receipt row changes, so the instance's activation watcher reloads exactly that component. Unchanged bytes stage nothing. */
export async function stageServeInstanceComponentV1(layout: Pick<ServeInstanceLayoutV1, "variant" | "profile" | "activation" | "modules">, input: Readonly<{ sourceModuleRoot: string; pluginId: string; directoryName: string; sourceContentSha256?: string; now?: number; signal?: AbortSignal; expectedSourceDigest?: string; beforePublish?: (receipt: ActivationReceipt, source: string) => void | Promise<void> }>): Promise<ServeInstanceStageV1> {
  const { pluginId, directoryName, signal } = input;
  const source = join(input.sourceModuleRoot, directoryName), destination = join(layout.modules, directoryName);
  const artifactSha256 = input.expectedSourceDigest ?? await activationComponentDigestV1(source, signal);
  const receiptPath = join(layout.activation, ACTIVATION_RECEIPT_FILE);
  const current = (): ActivationReceipt | undefined => existsSync(receiptPath) ? readActivationReceipt(layout.activation) : undefined;
  if (current()?.plugins.find(row => row.pluginId === pluginId)?.artifactSha256 === artifactSha256 && existsSync(join(destination, MODULE_BRIDGE_FILE))) {
    const installed = await activationComponentDigestV1(destination, signal);
    const unchanged = current();
    if (installed === artifactSha256 && unchanged?.plugins.some(row => row.pluginId === pluginId && row.artifactSha256 === artifactSha256 && row.sourceContentSha256 === input.sourceContentSha256)) {
      await input.beforePublish?.(unchanged, source);
      signal?.throwIfAborted();
      return { pluginId, changed: false, artifactSha256 };
    }
  }
  mkdirSync(layout.modules, { recursive: true });
  if (!lstatSync(source).isDirectory()) throw Error("Physical source directory required");
  const stage = mkdtempSync(join(layout.modules, ".s"));
  try {
    signal?.throwIfAborted();
    for (const name of await readdir(source)) await cp(join(source, name), join(stage, name), {
      recursive: true, mode: fsConstants.COPYFILE_FICLONE, errorOnExist: true, force: false, verbatimSymlinks: true,
      filter: () => { signal?.throwIfAborted(); return true; },
    });
    if (await activationComponentDigestV1(stage, signal) !== artifactSha256) throw Error("Browser component changed during staging");
    const previous = current();
    const completed = [...(previous?.plugins ?? []).filter(row => row.pluginId !== pluginId), { pluginId, artifactSha256, sourceContentSha256: input.sourceContentSha256 }];
    const next = nextActivationReceipt(layout.variant, layout.profile, completed, previous, input.now);
    signal?.throwIfAborted();
    if (input.beforePublish) {
      await input.beforePublish(next, source);
      signal?.throwIfAborted();
      if (await activationComponentDigestV1(stage, signal) !== artifactSha256) throw Error("Browser component changed before publication");
    }
    replaceDirectory(stage, destination, () => publishActivationReceipt(layout.activation, next));
    return { pluginId, changed: true, artifactSha256 };
  } finally { rmSync(stage, { recursive: true, force: true }); }
}

/** 🌱️ Seeds an instance from the shared build output: the installed extensions, the shared directories (vendor shims, shards) and every component the shared receipt activated, each staged on its own, so a fresh instance serves what was built and a warm one restages only what changed. */
export async function seedServeInstanceV1(layout: ServeInstanceLayoutV1, input: Readonly<{ sourceModuleRoot: string; sourceExtensionsRoot?: string; sourceReceipt: ActivationReceipt; directoryName: (pluginId: string) => string; fontAsset: string; now?: number; signal?: AbortSignal }>): Promise<readonly ServeInstanceStageV1[]> {
  if (input.sourceReceipt.variant !== layout.variant || input.sourceReceipt.profile !== layout.profile) throw Error("Serve instance seed identity mismatch");
  input.signal?.throwIfAborted();
  const support = new Map<string, string>();
  for (const directory of [PREVIEW2_VENDOR_RELATIVE, MODULE_SHARD_DIRECTORY]) for (const [name, path] of artifactFiles(join(input.sourceModuleRoot, directory))) support.set(join(directory, name), path);
  support.set(FONT_ASSET, input.fontAsset);
  const supportDigest = await activationFilesDigest(support, input.signal);
  const digests=new Map<string,string>();
  for(const row of input.sourceReceipt.plugins){const digest=await activationComponentDigestV1(join(input.sourceModuleRoot,input.directoryName(row.pluginId)),input.signal);if(activationArtifactDigestV1(supportDigest,digest)!==row.artifactSha256)throw Error(`Activation artifact differs: ${row.pluginId}`);digests.set(row.pluginId,digest);}
  if (input.sourceExtensionsRoot !== undefined && existsSync(input.sourceExtensionsRoot)) swapIn(input.sourceExtensionsRoot, layout.extensions); else mkdirSync(layout.extensions, { recursive: true });
  for (const shared of SERVE_INSTANCE_POLICY_V1.sharedDirectories) if (existsSync(join(input.sourceModuleRoot, shared))) swapIn(join(input.sourceModuleRoot, shared), join(layout.modules, shared));
  const staged: ServeInstanceStageV1[] = [];
  for (const row of input.sourceReceipt.plugins) staged.push(await stageServeInstanceComponentV1(layout, { sourceModuleRoot: input.sourceModuleRoot, pluginId: row.pluginId, directoryName: input.directoryName(row.pluginId), sourceContentSha256: row.sourceContentSha256, now: input.now, signal: input.signal, expectedSourceDigest:digests.get(row.pluginId)! }));
  return staged;
}
