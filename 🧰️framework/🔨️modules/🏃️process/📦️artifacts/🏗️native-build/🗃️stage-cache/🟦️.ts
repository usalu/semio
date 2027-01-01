import { machOSignatureDefectV1 } from "../🔏️signature/🟦️.ts";
import { constants, createReadStream } from "node:fs";
import { copyFile, lstat, mkdir, open, opendir, readdir, readFile, rename, rm, unlink, writeFile } from "node:fs/promises";
import { createHash, randomUUID } from "node:crypto";
import { dirname, join, relative, resolve, sep } from "node:path";
import { validateJsonSchemaSubset } from "../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };
import { ConcurrentEditErrorV1, concurrentEditV1, filesystemBusyErrorV1, retryOnConcurrentEditV1 } from "../../../../📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import { createRequestedIssuedResourceControlV1 } from "../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import { acquireResourceLease, ResourceLeaseTimeoutErrorV1, checkResourceLeaseControl, type ResourceLeaseControl } from "../../../🔒️leases/🟦️.ts";
import { refuseNativeBuildV1 } from "../📖️texts/🟦️.ts";

/** 🛻️ Publishes a staged entry directory, retrying a busy rename (a Windows scanner or indexer still holding one of its files) on the `read` layer's declared pauses; the last busy failure is thrown as it was. See https://learn.microsoft.com/windows/win32/fileio/obtaining-a-handle-to-a-file-for-renaming */
export async function renameBusyDirectoryV1(from: string, to: string, signal?: AbortSignal, platform: string = process.platform, move: (from: string, to: string) => Promise<void> = rename): Promise<void> {
  let original: unknown;
  try {
    await retryOnConcurrentEditV1("read", async () => {
      try { await move(from, to); }
      catch (error) { if (!filesystemBusyErrorV1(error, platform) || (error as { code?: string }).code === "EEXIST") throw error; original = error; throw concurrentEditV1("busy", to, String((error as { code?: string }).code)); }
    }, { onRetry: () => undefined, ...signal ? { signal } : {} });
  } catch (error) { throw error instanceof ConcurrentEditErrorV1 && original !== undefined ? original : error; }
}

/** 🔏️ Stage cache policy: warm and fresh store names, the entry manifest and the temporary prefix. */
export const STAGE_CACHE_POLICY_V1 = schema.definitions.Policy.const;

/** 🔑️ What a post-link stage is a pure function of: the digests of its inputs, the identities of its tools and its own schema version (`StageKeyV1`). */
export type StageKeyV1 = Readonly<{ stage: string; schemaVersion: number; inputs: Readonly<Record<string, string>>; tools: Readonly<Record<string, string>> }>;

/** 📄️ One stored output file. */
export type StageFileV1 = Readonly<{ path: string; sha256: string; bytes: number }>;

/** 🧾️ The manifest stored beside a stage's outputs (`StageEntryV1`). */
export type StageEntryV1 = Readonly<{ version: 1; key: StageKeyV1; digest: string; files: readonly StageFileV1[] }>;

/** 🎯️ How one stage request was served. */
export type StageResultV1 = Readonly<{ hit: boolean; digest: string; files: readonly StageFileV1[] }>;

/** 📊️ Local hits, fleet hits (served by the fleet cache), misses and bytes of one cache instance. */
export type StageCacheStatsV1 = Readonly<{ hits: number; fleetHits: number; misses: number; restoredBytes: number; storedBytes: number }>;

/** ☁️ A producer of a stage on another machine: it fills `directory` with exactly the files `produce` would write and answers `true`, or answers `false` when the step ran nowhere else (no idle machine, a refusal, a fault, a cancel) and the caller produces it here. It never fails a stage: its faults are `false`. */
export type StageRemoteV1 = (directory: string, signal: AbortSignal) => Promise<boolean>;

/** 🗃️ A content-addressed store of stage outputs. `slot` names the unit a request belongs to without its content inputs (the module a stage builds): a newer key of one slot supersedes the older ones, which a sharing cache reclaims; the local store itself ignores it. `remote` is how a sharing cache may produce a missing entry on another machine of the fleet instead of here (the local store itself ignores it). */
export interface StageCacheV1 {
  readonly root: string;
  run(key: StageKeyV1, output: string, produce: (directory: string, releaseClaim: () => Promise<void>) => Promise<void>, signal?: AbortSignal, slot?: string, remote?: StageRemoteV1): Promise<StageResultV1>;
  stats(): StageCacheStatsV1;
}

/** 🛂️ Validates one value against a named stage cache schema definition. */
function admitDefinition<T>(name: keyof typeof schema.definitions, value: unknown): T {
  const errors = validateJsonSchemaSubset(schema.definitions[name], value, schema);
  if (errors.length) throw Error(`Invalid ${name}: ${errors.join("; ")}`);
  return value as T;
}

/** 🔤️ Object keys ordered by their UTF-8 bytes (Unicode code point order), recursively, so every language serializes one key to the same bytes. */
function canonical(value: unknown): unknown {
  if (Array.isArray(value)) return value.map(canonical);
  if (value === null || typeof value !== "object") return value;
  return Object.fromEntries(Object.keys(value).sort((left, right) => Buffer.compare(Buffer.from(left), Buffer.from(right))).map((key) => [key, canonical((value as Record<string, unknown>)[key])]));
}

/** ⌨️ The canonical bytes of a stage key: recursively ordered keys, no whitespace, UTF-8. */
export function stageKeyCanonicalV1(key: StageKeyV1): string {
  return JSON.stringify(canonical(admitDefinition<StageKeyV1>("StageKeyV1", key)));
}

/** #️⃣ The SHA-256 of a stage key's canonical bytes: the directory its outputs live under.
 * @see ./🧫️fixtures/🔣️.json */
export function stageKeyDigestV1(key: StageKeyV1): string {
  return createHash("sha256").update(stageKeyCanonicalV1(key)).digest("hex");
}

/** 🗂️ Streams one file through SHA-256. */
export function fileSha256V1(path: string): Promise<string> {
  return new Promise((accept, reject) => {
    const hash = createHash("sha256");
    createReadStream(path).on("error", reject).on("data", (chunk) => hash.update(chunk)).on("end", () => accept(hash.digest("hex")));
  });
}

/** 🌲️ Every regular file below `root` as `/`-separated relative paths in UTF-8 byte order; links and other kinds are refused. */
async function regularFiles(root: string): Promise<string[]> {
  const found: string[] = [];
  const walk = async (directory: string): Promise<void> => {
    for (const entry of await readdir(directory, { withFileTypes: true })) {
      const path = join(directory, entry.name);
      if (entry.isDirectory()) await walk(path);
      else if (entry.isFile()) found.push(relative(root, path).split(sep).join("/"));
      else throw Error(`Stage output must hold regular files only: ${path}`);
    }
  };
  await walk(root);
  return found.sort((left, right) => Buffer.compare(Buffer.from(left), Buffer.from(right)));
}

/** 📥️ Copies the stored files into a fresh output directory (copy-on-write clones where the filesystem offers them) and verifies every digest. */
async function restore(entry: string, files: readonly StageFileV1[], output: string): Promise<number> {
  await rm(output, { recursive: true, force: true });
  await mkdir(output, { recursive: true });
  let bytes = 0;
  for (const file of files) {
    const source = join(entry, ...file.path.split("/")), target = join(output, ...file.path.split("/"));
    await mkdir(dirname(target), { recursive: true });
    await copyFile(source, target, constants.COPYFILE_FICLONE);
    if ((await lstat(target)).size !== file.bytes || await fileSha256V1(target) !== file.sha256) throw Error(`Stage cache entry changed: ${source}`);
    const defect=await machOSignatureDefectV1(target);if(defect)throw Error(`Stage cache entry is unsound: ${source}: ${defect}`);
    bytes += file.bytes;
  }
  return bytes;
}

/** 📖️ The admitted entry manifest stored under `entry`, or `null` when none is complete. */
async function readEntry(entry: string, digest: string): Promise<StageEntryV1 | null> {
  const text = await readFile(join(entry, STAGE_CACHE_POLICY_V1.entryFile), "utf8").catch(() => null);
  if (text === null) return null;
  const value = admitDefinition<StageEntryV1>("StageEntryV1", JSON.parse(text));
  if (value.digest !== digest || stageKeyDigestV1(value.key) !== digest) throw refuseNativeBuildV1("failed","stage-cache.stage-cache-entry-names-another-key",{entry:String(entry)});
  return value;
}

/** 🔒️ Cross-process custody for a single content-addressed entry. */
export type StageEntryCustodyV1 = Readonly<{ acquire(root:string, stage:string, digest:string, mode:"shared"|"exclusive", wait:boolean, signal?:AbortSignal):Promise<Readonly<{release():void}>|undefined> }>;

/** 🎟️ Binds entry custody to an issued repository lease control. */
export function stageEntryCustodyV1(directory:string, control:ResourceLeaseControl):StageEntryCustodyV1 {
  return {async acquire(root, stage, digest, mode, wait, signal) {
    checkResourceLeaseControl(control);
    const resource="native-stage-entry:"+createHash("sha256").update(resolve(root)).update("\0").update(stage).update("\0").update(digest).digest("hex");
    const phase=signal && signal!==control.signal ? createRequestedIssuedResourceControlV1(control,0,signal) : control;
    try { return await acquireResourceLease({directory, resource, mode, signal:phase.signal, control:phase, ...wait ? {} : {timeoutMs:0}}); }
    catch (error) { if (!wait && error instanceof ResourceLeaseTimeoutErrorV1) return undefined; throw error; }
  }};
}

/** 🔓️ Opens the stage cache at `root` (`⚡️cache/stages` for a warm build, `<generation>/s` for a fresh one). A request whose key is stored restores its files; a
 * miss runs `produce` into a private directory, records every file with its digest and publishes the entry by one atomic rename, so concurrent builders of
 * one key never see a half-written entry and the second publisher keeps the first entry. Outputs are restored, never linked, so a consumer cannot alter an entry.
 * @see ./🧬️schema/🔣️.json
 * @see ../🧩️component-pass/🟦️.ts */
export function stageCacheV1(root: string, custody?: StageEntryCustodyV1): StageCacheV1 {
  let hits = 0, misses = 0, restoredBytes = 0, storedBytes = 0;
  return {
    root,
    async run(key, output, produce, signal) {
      const digest = stageKeyDigestV1(key), entry = join(root, key.stage, digest);
      signal?.throwIfAborted();
      const reader = await custody?.acquire(root, key.stage, digest, "shared", true, signal);
      if (custody && !reader) throw Error("Stage entry reader custody required");
      try {
        const stored = await readEntry(entry, digest);
        if (stored) {
          restoredBytes += await restore(entry, stored.files, output);
          hits++;
          return Object.freeze({ hit: true, digest, files: stored.files });
        }
      } finally { reader?.release(); }
      await mkdir(join(root, key.stage), { recursive: true });
      const temporary = join(root, key.stage, `${STAGE_CACHE_POLICY_V1.temporaryPrefix}${randomUUID()}`);
      await mkdir(temporary);
      try {
        await produce(temporary, async () => undefined);
        signal?.throwIfAborted();
        const files: StageFileV1[] = [];
        for (const path of await regularFiles(temporary)) {
          const file = join(temporary, ...path.split("/"));
          files.push({ path, sha256: await fileSha256V1(file), bytes: (await lstat(file)).size });
        }
        const manifest: StageEntryV1 = admitDefinition<StageEntryV1>("StageEntryV1", { version: 1, key, digest, files });
        await writeFile(join(temporary, STAGE_CACHE_POLICY_V1.entryFile), `${JSON.stringify(manifest)}\n`, { flag: "wx" });
        const writer = await custody?.acquire(root, key.stage, digest, "exclusive", true, signal);
        if (custody && !writer) throw Error("Stage entry writer custody required");
        try {
          try { await renameBusyDirectoryV1(temporary, entry, signal); storedBytes += files.reduce((sum, file) => sum + file.bytes, 0); }
          catch (error) { if (!["EEXIST", "ENOTEMPTY", "EPERM"].includes((error as { code?: string }).code ?? "") || !await readEntry(entry, digest)) throw error; }
          misses++;
          const published = (await readEntry(entry, digest))!;
          restoredBytes += await restore(entry, published.files, output);
          return Object.freeze({ hit: false, digest, files: published.files });
        } finally { writer?.release(); }
      } finally {
        await rm(temporary, { recursive: true, force: true });
      }
    },
    stats: () => Object.freeze({ hits, fleetHits: 0, misses, restoredBytes, storedBytes }),
  };
}

type StageRetirementReceiptV1=Readonly<{version:1;stage:string;digest:string;retired:string}>;

/** 📒️ Reads only a bounded, physical receipt whose stage and retirement name match. */
async function readRetirementReceiptV1(stagePath:string,stage:string,retired:string,device:number):Promise<StageRetirementReceiptV1|undefined>{
  const path=join(stagePath,retired+".json"),st=await lstat(path).catch(()=>undefined);
  if (!st?.isFile() || st.isSymbolicLink() || st.nlink!==1 || st.dev!==device || st.size>4096) return undefined;
  try {const row=admitDefinition<StageRetirementReceiptV1>("RetirementReceiptV1",JSON.parse(await readFile(path,"utf8")));return row.stage===stage && row.retired===retired ? row : undefined;} catch {return undefined;}
}

/** 💾️ Syncs a directory where the platform exposes directory synchronization. */
async function syncStageDirectoryV1(path:string):Promise<void>{if(process.platform==="win32")return;const handle=await open(path,"r");try{await handle.sync();}finally{await handle.close();}}

/** 🧹️ Retires bounded admitted entries under their nonblocking exclusive custody; caller must also hold compiler image maintenance custody. */
export async function reclaimStageCacheV1(root:string, custody:StageEntryCustodyV1, policy:Readonly<{maxEntries:number;maxDeletes:number;targetFreeBytes:number}>, options:Readonly<{signal:AbortSignal;freeBytes:()=>Promise<number>;check:()=>void}>):Promise<Readonly<{examined:number;deleted:number;freeBytes:number}>> {
  admitDefinition("ReclaimPolicyV1",policy);
  const base=resolve(root);
  const measure=async()=>{options.signal.throwIfAborted();options.check();const bytes=await options.freeBytes();if (!Number.isSafeInteger(bytes) || bytes<0) throw Error("Finite stage backing free bytes required");return bytes;};
  let examined=0,deleted=0,freeBytes=await measure();
  const rootStat=await lstat(base).catch(error=>{if ((error as NodeJS.ErrnoException).code==="ENOENT") return undefined;throw error;});
  if (!rootStat) return Object.freeze({examined,deleted,freeBytes});
  if (!rootStat.isDirectory() || rootStat.isSymbolicLink()) throw Error("Physical stage cache root required");
  const candidates:{stage:string;digest:string;mtime:number;retired?:string}[]=[];
  const stages=await opendir(base);
  try { for await (const stage of stages) {
    options.signal.throwIfAborted(); options.check();
    if (examined>=policy.maxEntries) break;
    examined++;
    if (!stage.isDirectory() || !/^[a-z][a-z0-9-]{0,47}$/.test(stage.name)) continue;
    const stagePath=join(base,stage.name), stageStat=await lstat(stagePath);
    if (!stageStat.isDirectory() || stageStat.isSymbolicLink() || stageStat.dev!==rootStat.dev) continue;
    const entries=await opendir(stagePath);
    try { for await (const item of entries) {
      options.signal.throwIfAborted(); options.check();
      if (examined>=policy.maxEntries) break;
      examined++;
      if (!item.isDirectory()) continue;
      const st=await lstat(join(stagePath,item.name)).catch(()=>undefined);
      if (!st?.isDirectory() || st.isSymbolicLink() || st.dev!==rootStat.dev) continue;
      if (/^[0-9a-f]{64}$/.test(item.name)) candidates.push({stage:stage.name,digest:item.name,mtime:st.mtimeMs});
      else if (/^\.retired-[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/.test(item.name)) {
        const receipt=await readRetirementReceiptV1(stagePath,stage.name,item.name,rootStat.dev);
        if(receipt)candidates.push({stage:stage.name,digest:receipt.digest,mtime:st.mtimeMs,retired:item.name});
      }
    }} finally { await entries.close().catch(()=>undefined); }
  }} finally { await stages.close().catch(()=>undefined); }
  candidates.sort((a,b)=>a.mtime-b.mtime || a.stage.localeCompare(b.stage) || a.digest.localeCompare(b.digest));
  for (const candidate of candidates) {
    options.signal.throwIfAborted(); options.check();
    if (deleted>=policy.maxDeletes || freeBytes>=policy.targetFreeBytes) break;
    const lease=await custody.acquire(base,candidate.stage,candidate.digest,"exclusive",false,options.signal);
    if (!lease) continue;
    try {
      options.check();
      const stagePath=join(base,candidate.stage), parent=await lstat(stagePath).catch(()=>undefined);
      if (!parent?.isDirectory() || parent.isSymbolicLink() || parent.dev!==rootStat.dev) continue;
      let retired:string,receiptPath:string;
      if(candidate.retired){
        const receipt=await readRetirementReceiptV1(stagePath,candidate.stage,candidate.retired,rootStat.dev),st=await lstat(join(stagePath,candidate.retired)).catch(()=>undefined);
        if(!receipt || receipt.digest!==candidate.digest || !st?.isDirectory() || st.isSymbolicLink() || st.dev!==rootStat.dev)continue;
        retired=join(stagePath,candidate.retired);receiptPath=retired+".json";
      }else{
        const entry=join(stagePath,candidate.digest),st=await lstat(entry).catch(()=>undefined),manifest=await lstat(join(entry,STAGE_CACHE_POLICY_V1.entryFile)).catch(()=>undefined);
        if (!st?.isDirectory() || st.isSymbolicLink() || st.dev!==rootStat.dev || !manifest?.isFile() || manifest.isSymbolicLink() || manifest.dev!==rootStat.dev) continue;
        const admitted=await readEntry(entry,candidate.digest).catch(()=>null);
        if (!admitted || admitted.key.stage!==candidate.stage) continue;
        options.signal.throwIfAborted(); options.check();
        const name=STAGE_CACHE_POLICY_V1.retirementPrefix+randomUUID();retired=join(stagePath,name);receiptPath=retired+".json";
        const receipt=admitDefinition<StageRetirementReceiptV1>("RetirementReceiptV1",{version:1,stage:candidate.stage,digest:candidate.digest,retired:name});
        const handle=await open(receiptPath,"wx",0o600);try{await handle.writeFile(JSON.stringify(receipt)+"\n");await handle.sync();}finally{await handle.close();}
        await syncStageDirectoryV1(stagePath);options.signal.throwIfAborted();options.check();
        await renameBusyDirectoryV1(entry,retired,options.signal);await syncStageDirectoryV1(stagePath);
      }
      options.signal.throwIfAborted();options.check();
      await rm(retired,{recursive:true});await syncStageDirectoryV1(stagePath);await unlink(receiptPath);await syncStageDirectoryV1(stagePath);deleted++;
      freeBytes=await measure();
    } finally { lease.release(); }
  }
  return Object.freeze({examined,deleted,freeBytes});
}
