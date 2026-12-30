import{machinePathV1}from"../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {repositoryCacheStorePartitionRootV1} from "../../../💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts";
import { createIssuedResourceControlV1 } from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import{fleetFetchContextV1,pinnedFetchV1}from"../../🛰️fleet-fetch/🟦️.ts";
import { createHash } from "node:crypto";
import { lstatSync, mkdirSync, mkdtempSync, readFileSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { open } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { Script } from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { getWorkspaceRoot } from "../../../../📦️packages/🟦️typescript/📇️inventory/🗂️workspaces/🟦️.ts";
import { withResourceLeases } from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import { runTool } from "../../../../📦️packages/🟦️typescript/💾️storage/⚡️caching/🚀️bootstrap/📦️dependencies/🟦️.ts";
import { repositoryCargoPreparationStorageV1 } from "../../../../📦️packages/🟦️typescript/📦️artifacts/📋️native-orchestration/📥️invocation/🛠️preparation/🟦️.ts";
import binaryenSchema from "./🧬️schema/🔣️.json" with { type: "json" };
import { withRepositoryToolingStoreV1, type RepositoryToolingStoreV1 } from "../../../../📦️packages/🟦️typescript/💾️storage/🔒️enforcement/🛠️tools/🟦️.ts";
import { repositoryCachePartitionRootV1 } from "../../../../📦️packages/🟦️typescript/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts";
import { requireNativeStorageReservationV1 } from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🟦️.ts";
import { requireNativeStoragePathV1 } from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import { runtimeWhichV1 } from "../../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🚀️process/🟦️.ts";


const binaryenManifest=binaryenSchema.definitions.Release.const;

export type BinaryenDistribution = { readonly platform: string; readonly architecture: string; readonly archive: string; readonly bytes: number; readonly sha256: string };
const manifest: { version: string; release: string; platforms: BinaryenDistribution[] } = binaryenManifest;
const owner = "workspace:deps-wasm-opt";
const digest = (path: string): string => createHash("sha256").update(readFileSync(path)).digest("hex");

/** 🧭️ Selects a published, checksum-pinned native distribution. */
export function binaryenDistribution(platform = process.platform as string, architecture = process.arch as string): BinaryenDistribution {
  const row = manifest.platforms.find(row => row.platform === platform && row.architecture === architecture);
  if (!row) throw new Error(`Unsupported Binaryen host: ${platform}/${architecture}`);
  return row;
}

/** 🪪️ Hashes the intended toolchain independently of installation state. */
export function binaryenIdentity(platform = process.platform as string, architecture = process.arch as string): string {
  return `binaryen:${manifest.version}:${platform}/${architecture}:${binaryenDistribution(platform, architecture).sha256}`;
}

/** 📦️ Retains the optimizer and its dynamic libraries while rejecting nonportable archive paths. */
export function binaryenMembers(members: readonly string[], platform: string): string[] {
  const prefix = `binaryen-version_${manifest.version}/`, selected: string[] = [];
  for (const member of members) {
    if (!member.startsWith(prefix) || /[\\:\x00-\x1f]/.test(member) || member.replace(/\/$/, "").split("/").some(part => !part || part === "." || part === "..")) throw new Error(`Invalid Binaryen archive member: ${member}`);
    const path = member.slice(prefix.length);
    if (path === `bin/wasm-opt${platform === "win32" ? ".exe" : ""}` || /^(?:bin|lib)\/[a-zA-Z0-9_.+-]+(?:\.dylib|\.dll|\.so(?:\.[0-9]+)*)$/.test(path)) selected.push(path);
  }
  if (new Set(selected).size !== selected.length) throw new Error("Invalid duplicate Binaryen archive members");
  return selected;
}

/** 🛣️ Keeps immutable native tools outside compiler and task-result stores. */
export function binaryenDirectory(workspace: string): string {
  const row = binaryenDistribution();
  return join(repositoryCachePartitionRootV1(workspace,"tools"), "binaryen", manifest.version, `${row.platform}-${row.architecture}-${row.sha256}`);
}

/** 🔒️ Rejects substituted directories before reading or publishing tool state. */
function regularDirectory(path: string): void {
  for (let current = resolve(path); ; current = dirname(current)) {
    try { const stat = lstatSync(current); if (!stat.isDirectory() || stat.isSymbolicLink()) throw new Error(`Invalid Binaryen directory: ${current}`); }
    catch (error) { if ((error as NodeJS.ErrnoException).code !== "ENOENT") throw error; }
    if (dirname(current) === current) return;
  }
}

/** 🔐️ Checks the optimizer and every required library against the verified archive receipt. */
export function preparedBinaryen(workspace: string): string {
  const directory = binaryenDirectory(workspace), executable = `bin/wasm-opt${process.platform === "win32" ? ".exe" : ""}`;
  regularDirectory(directory);
  const receipt = JSON.parse(readFileSync(join(directory, ".toolchain.json"), "utf8"));
  if (receipt.owner !== owner || receipt.identity !== binaryenIdentity() || !receipt.files?.[executable]) throw new Error("Binaryen installation identity mismatch");
  const names = Object.keys(receipt.files);
  if (binaryenMembers(names.map(path => `binaryen-version_${manifest.version}/${path}`), process.platform).length !== names.length) throw new Error("Invalid Binaryen receipt paths");
  for (const name of names) {
    const path = join(directory, name); regularDirectory(dirname(path));
    const stat = lstatSync(path);
    if (!stat.isFile() || stat.isSymbolicLink() || digest(path) !== receipt.files[name]) throw new Error(`Binaryen installation checksum mismatch: ${name}`);
  }
  return join(directory, executable);
}

/** 🌐️ Follows the pinned GitHub release to its asset host without forwarding credentials. */
export async function binaryenReleaseFetchV1(url:string,signal:AbortSignal,ask:typeof fetch=fetch):Promise<Response> {
  if (!manifest.platforms.some(row => url === `${manifest.release}/${row.archive}`)) throw new Error("Declared Binaryen release required");
  const response = await ask(url, { signal, redirect: "manual" });
  if (response.status < 300 || response.status >= 400) return response;
  const location = response.headers.get("location");
  await response.body?.cancel();
  if (!location) throw new Error("Binaryen release redirect missing");
  const target = new URL(location, url);
  if (target.origin !== "https://release-assets.githubusercontent.com" || target.username || target.password) throw new Error("Binaryen release redirect refused");
  return ask(target.href, { signal, redirect: "error" });
}

/** 🚦️ Requires a local optimizer when the authenticated caller is offline. */
export function binaryenPreparationV1(offline:boolean,present:boolean):"ready"|"install"{
 if(present)return "ready";
 if(offline)throw Error("Offline Binaryen optimizer is not available locally");
 return "install";
}

/** 📥️ Acquires one pinned optimizer in an isolated directory and publishes it atomically. */
export async function prepareBinaryen(workspace: string, store:RepositoryToolingStoreV1,offline=false): Promise<string> {
  requireNativeStorageReservationV1(store.storage,store.control);await store.recheck();if(store.root!==repositoryCacheStorePartitionRootV1(store,workspace,"tools"))throw new Error("Original declared Binaryen tools partition required");const signal=store.control.signal;signal.throwIfAborted();
  const row = binaryenDistribution(), directory = requireNativeStoragePathV1(store.root,binaryenDirectory(workspace)), parent = dirname(directory);
  regularDirectory(parent); mkdirSync(parent, { recursive: true });
  return withResourceLeases({ directory: machinePathV1(workspace, ".cache/b/l/m/data"), signal,control:store.control, resources: [{ resource: binaryenIdentity(), mode: "exclusive" }] }, async () => {
    let present = true;
    try { lstatSync(directory); } catch (error) { if ((error as NodeJS.ErrnoException).code !== "ENOENT") throw error; present = false; }
    if (binaryenPreparationV1(offline,present)==="ready") return preparedBinaryen(workspace);
    const temporary = mkdtempSync(join(parent, ".prepare-"));
    const progress = setInterval(() => console.log(`Preparing Binaryen ${manifest.version}…`), 10000);
    try {
      console.log(`Downloading pinned Binaryen ${manifest.version} for ${row.platform}/${row.architecture}…`);
      const url = `${manifest.release}/${row.archive}`, context = fleetFetchContextV1(process.env, workspace);
      const upstream = ((input: RequestInfo | URL, init?: RequestInit) => String(input) === url ? binaryenReleaseFetchV1(url, signal) : context.fetch(input, init)) as typeof fetch;
      const response = await pinnedFetchV1({ ...context, fetch: upstream }, {url, sha256:row.sha256, bytes:row.bytes}, { signal });
      if (!response.ok || !response.body) throw new Error(`Binaryen download failed: ${response.status}`);
      const archive = join(temporary, "binaryen.tar.gz"), file = await open(archive, "wx"), hash = createHash("sha256");
      let bytes = 0;
      const reader = response.body.getReader();
      try {
        for (let read = await reader.read(); !read.done; read = await reader.read()) {
          const chunk = read.value;
          signal.throwIfAborted(); bytes += chunk.byteLength;
          if (bytes > row.bytes) throw new Error("Binaryen archive exceeds its pinned size");
          hash.update(chunk); await file.writeFile(chunk);
        }
      } catch (error) { await reader.cancel().catch(() => undefined); throw error; } finally { await file.close(); }
      if (bytes !== row.bytes || hash.digest("hex") !== row.sha256) throw new Error("Binaryen archive checksum mismatch");
      const members = (await runTool("tar",["-tzf", "binaryen.tar.gz"],temporary,signal,true,store.environment,repositoryCargoPreparationStorageV1(workspace))).trim().split(/\r?\n/);
      const selected = binaryenMembers(members, process.platform), prefix = `binaryen-version_${manifest.version}`;
      const executable = `bin/wasm-opt${process.platform === "win32" ? ".exe" : ""}`;
      if (!selected.includes(executable)) throw new Error("Binaryen archive has no optimizer");
      await runTool("tar",["-xzf", "binaryen.tar.gz", "-C", ".", ...selected.map(path => `${prefix}/${path}`)],temporary,signal,false,store.environment,repositoryCargoPreparationStorageV1(workspace));
      const payload = join(temporary, prefix), files: Record<string, string> = {};
      for (const name of selected) {
        const path = join(payload, name); regularDirectory(dirname(path));
        if (!lstatSync(path).isFile() || lstatSync(path).isSymbolicLink()) throw new Error(`Invalid Binaryen payload: ${name}`);
        files[name] = digest(path);
      }
      const version = await runTool(join(payload, executable),["--version"],temporary,signal,true,store.environment,repositoryCargoPreparationStorageV1(workspace));
      if (version.trim() !== `wasm-opt version ${manifest.version} (version_${manifest.version})`) throw new Error(`Binaryen version mismatch: ${version.trim()}`);
      writeFileSync(join(payload, ".toolchain.json"), JSON.stringify({ owner, identity: binaryenIdentity(), files }) + "\n");
      signal.throwIfAborted(); renameSync(payload, directory);
      return preparedBinaryen(workspace);
    } finally { clearInterval(progress); rmSync(temporary, { recursive: true, force: true }); }
  });
}

export class PrepareScript extends Script {
  async run(args: string[]): Promise<void> {
    if (args.length) throw new Error("Optimizer preparation accepts no arguments");
    await withRepositoryToolingStoreV1(getWorkspaceRoot(),this.invocation,createIssuedResourceControlV1(this.invocation,"cache:entry",0),async store=>{const executable=await prepareBinaryen(getWorkspaceRoot(),store);});
  }
}

/** 🔏️ Hashes tool versions without application imports or acquisition side effects. */
export class FingerprintScript extends Script {
  async run(args: string[]): Promise<void> {
    if (args.length) throw new Error("Tool fingerprint accepts no arguments");
    const controller = new AbortController(), stop = (): void => controller.abort(new Error("Tool fingerprint cancelled"));
    process.once("SIGINT", stop); process.once("SIGTERM", stop);
    try {
      const versions: Record<string, string> = {};
      for (const tool of ["wasm-pack", "wasm-bindgen", "wasm-opt", "trunk"]) {
        controller.signal.throwIfAborted();
        const override = tool === "wasm-bindgen" ? process.env.SEMIO_TOOL_WASM_BINDGEN : tool === "wasm-opt" ? process.env.SEMIO_WASM_OPT_BIN : undefined;
        if (tool === "wasm-opt" && !override) { versions[tool] = binaryenIdentity(); continue; }
        const path = override ? resolve(getWorkspaceRoot(), override) : runtimeWhichV1(tool, { PATH: process.env.PATH });
        if (!path) { versions[tool] = "unavailable"; continue; }
        const version = (await runTool(path,["--version"],getWorkspaceRoot(),AbortSignal.any([controller.signal, AbortSignal.timeout(10000)]),true,process.env,repositoryCargoPreparationStorageV1(process.cwd()))).trim();
        if (!version) throw new Error(`Cannot fingerprint ${tool}`);
        versions[tool] = version;
      }
      console.log(JSON.stringify(versions));
    } finally { process.removeListener("SIGINT", stop); process.removeListener("SIGTERM", stop); }
  }
}
