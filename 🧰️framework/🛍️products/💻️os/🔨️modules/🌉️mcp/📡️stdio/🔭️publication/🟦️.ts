/** 🔭️ What the stdio front and the preparing process both observe about a publication: the catalog argument, the probe of the published executable and catalog, and the serving line. Imports stay light: the front loads this module for its whole life. */
import { createHash, randomUUID } from "node:crypto";
import { lstatSync, readFileSync, statSync, watch } from "node:fs";
import { basename, dirname, isAbsolute, join, resolve } from "node:path";
import type { PublishedCargoExecutableReceiptV1 } from "@semio-tech/process/cargo-test";
import {createMcpTemporaryOwnerV1} from "../../📦️binary/🧹️temporary/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../📦️packages/🟦️typescript/🧬️schema/🟦️.ts";
import warmGatewayPolicy from "../🚪️gateway/🧬️schema/🔣️.json" with { type: "json" };

/** 📇️ Takes the one explicit `--catalog <root>` off a launch argument list: the plugin catalog publication (`🦀️catalog.json` + `🔌️plugins.json`) the gateway compiles its capabilities from. The binary infers none from the repository (without it the catalog holds only the gateway's own tools), so the composition names it; `SEMIO_PLUGIN_CATALOG` in the caller's environment is the same input and `--catalog` wins. */
export function takeMcpPluginCatalog(args: readonly string[], repoRoot: string): { readonly args: string[]; readonly env: NodeJS.ProcessEnv; readonly target?: string } {
  const buildAt = args.indexOf("--catalog-target");
  const target = buildAt < 0 ? undefined : args[buildAt + 1];
  if (buildAt >= 0 && (!target || !/^@[a-z0-9-]+\/[a-z0-9-]+:[a-z0-9-]+$/u.test(target) || args.indexOf("--catalog-target", buildAt + 1) >= 0)) throw Error("--catalog-target takes exactly one owning build target");
  args = buildAt < 0 ? args : [...args.slice(0, buildAt), ...args.slice(buildAt + 2)];
  const at = args.indexOf("--catalog");
  if (at < 0) { if (target) throw Error("--catalog-target requires --catalog"); return { args: [...args], env: {} }; }
  const value = args[at + 1];
  if (!value || value.startsWith("-") || args.indexOf("--catalog", at + 1) >= 0) throw new Error("--catalog takes exactly one plugin catalog root");
  return { args: [...args.slice(0, at), ...args.slice(at + 2)], env: { SEMIO_PLUGIN_CATALOG: resolve(repoRoot, value) }, ...(target ? {target} : {}) };
}

/** 🔭️ What a launch can observe about a previously published server: whether a usable catalog publication exists, a fingerprint of the executable plus catalog publication (`🦀️catalog.json`, `🔌️plugins.json`), and a private copy of the executable the old server runs from while the refresh replaces the publication (`discard` removes every copy). */
export type McpPublicationProbeV1 = Readonly<{
  complete?: (binary: string) => boolean;
  watch?: (binary: string, changed: () => void, signal: AbortSignal) => void;
  publication?: typeof warmGatewayPolicy.definitions.Publication.const;
  usable: () => boolean; fingerprint: (binary: string) => string; snapshot: (binary: string) => string; snapshotVerified?: (binary:string,receipt:PublishedCargoExecutableReceiptV1,signal:AbortSignal)=>Promise<string>; discard: () => void; select?: (binary:string)=>void; begin?: (binary:string)=>object|undefined; claimReceipt?: (token:object|undefined)=>PublishedCargoExecutableReceiptV1|undefined; spawned?: (token:object|undefined,pid:number|undefined)=>void; settled?: (token:object|undefined)=>void }>;

/** 🔭️ Probes the executable and the `SEMIO_PLUGIN_CATALOG` publication named by `env`: the executable is compared by size, modification time and inode, the small catalog files by content hash. */
export function createMcpPublicationProbeV1(env: NodeJS.ProcessEnv = process.env, observation = warmGatewayPolicy.definitions.Publication.const as Readonly<{ marker: string; debounceMilliseconds: number; fallbackMilliseconds: number }>): McpPublicationProbeV1 {
  const files = (): string[] => env.SEMIO_PLUGIN_CATALOG ? ["🦀️catalog.json", "🔌️plugins.json"].map(name => join(env.SEMIO_PLUGIN_CATALOG!, name)) : [];
  const stamp = (path: string): string => { const facts = statSync(path); return `${path}:${facts.size}:${facts.mtimeMs}:${facts.ino}`; };
  const owner=createMcpTemporaryOwnerV1();
  return {
    publication: warmGatewayPolicy.definitions.Publication.const,
    complete: binary => {
      try {
        const directory = dirname(binary), marker = join(directory, observation.marker);
        const info = lstatSync(marker);
        if (!info.isFile() || info.size > 1048576) return false;
        const row = JSON.parse(readFileSync(marker, "utf8"));
        return row.version === 1 && Array.isArray(row.files) && row.files.includes(basename(binary)) &&
          row.files.every((name: unknown) => typeof name === "string" && name === basename(name) && !name.includes("\\") && lstatSync(join(directory, name)).isFile());
      } catch { return false; }
    },
    watch: (binary, changed, signal) => {
      if (signal.aborted) return;
      let timer: ReturnType<typeof setTimeout> | undefined, watcher: ReturnType<typeof watch> | undefined;
      const poll = setInterval(changed, observation.fallbackMilliseconds);
      try {
        watcher = watch(dirname(binary), () => {
          clearTimeout(timer);
          timer = setTimeout(changed, observation.debounceMilliseconds);
        });
        watcher.on("error", () => watcher?.close());
      } catch {}
      signal.addEventListener("abort", () => {
        clearInterval(poll);
        clearTimeout(timer);
        watcher?.close();
      }, { once: true });
    },
    usable: () => { try { return files().every(path => statSync(path).isFile()); } catch { return false; } },
    fingerprint: binary => {
      try { return [stamp(binary), ...files().map(path => `${path}:${createHash("sha256").update(readFileSync(path)).digest("hex")}`)].join("\n"); } catch { return `unreadable:${randomUUID()}`; }
    },
    snapshot: binary => owner.snapshot(binary),
    snapshotVerified: (binary,receipt,signal) => owner.snapshotVerified(binary,receipt,signal),
    select: binary => owner.select(binary),
    begin: binary => owner.begin(binary),
    claimReceipt: token => owner.claimReceipt(token),
    spawned: (token,pid) => owner.spawned(token,pid),
    settled: token => {try{owner.settled(token);}catch{}},
    discard: () => {try{owner.discard();}catch{}},
  };
}

export type ServingCatalogV1=Readonly<{sourceDigest:string;catalogRoot:string}>;

/** 🧾️ Formats the live executable claim and its verified catalog checkout when present. */
export function mcpServingPublicationLineV1(probe:Pick<McpPublicationProbeV1,"claimReceipt">|undefined,token:object|undefined,catalog?:ServingCatalogV1,nativePid?:number):string|undefined{
 const receipt=probe?.claimReceipt?.(token);
 if(!receipt)return;
 const record={version:receipt.version,digest:receipt.digest,bytes:receipt.bytes,...(nativePid===undefined?{}:{nativePid}),...(catalog===undefined?{}:{catalog})};
 if(validateJsonSchemaSubset(warmGatewayPolicy.definitions.ServingPublicationRecord,record).length)return;
 if(catalog&&(!isAbsolute(catalog.catalogRoot)||resolve(catalog.catalogRoot)!==catalog.catalogRoot))return;
 const policy=warmGatewayPolicy.definitions.ServingPublication.const,line=policy.prefix+JSON.stringify(record);
 if(Buffer.byteLength(line,"utf8")<=policy.maximumBytes)return line;
}
