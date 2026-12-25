import { createHash, randomUUID } from "node:crypto";
import { mkdirSync, readFileSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { dirname, isAbsolute, resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";

type RuntimeClosureInputV1 = Readonly<{
  entries: readonly string[];
  root?: string;
  timeoutMilliseconds: number;
  external(importer: string, path: string, dynamic: boolean): boolean;
}>;

type RuntimeClosureV1 = Readonly<{files: ReadonlySet<string>} | {problem: string}>;
type BundleMetadataV1 = Readonly<{outputs: Record<string,{inputs: Record<string,{bytesInOutput: number}>}>}>;

/** 🌳️ Resolve contributing sources using the managed JavaScript bundler. */
export async function sidecarRuntimeFilesV1(input: RuntimeClosureInputV1): Promise<RuntimeClosureV1> {
  const deadline = new AbortController();
  try {
    const operation = Bun.build({
      entrypoints: [...input.entries],
      root: input.root,
      target: "bun",
      packages: "external",
      metafile: true,
      throw: false,
      plugins: [{
        name: "sidecar-runtime",
        setup(build) {
          build.onResolve({filter: /^\./}, ({importer,path,kind}) => {
            if (!input.external(importer,resolve(dirname(importer),path),kind === "dynamic-import")) return;
            return {path,external:true};
          });
        },
      }],
    });
    const result = await Promise.race([operation,delay(input.timeoutMilliseconds,undefined,{signal:deadline.signal,ref:false})]);
    if (result === undefined) return {problem:`bundle exceeded ${input.timeoutMilliseconds} ms`};
    if (!result.success || !result.metafile) return {problem:result.logs.at(0)?.message ?? "bundle metadata unavailable"};
    const raw: string | BundleMetadataV1 = result.metafile;
    const metadata = (typeof raw === "string" ? JSON.parse(raw) : raw) as BundleMetadataV1;
    const files = new Set(input.entries);
    for (const output of Object.values(metadata.outputs)) {
      for (const [file,contribution] of Object.entries(output.inputs)) {
        if (contribution.bytesInOutput > 0) files.add(resolve(file));
      }
    }
    return {files};
  } catch (error) {
    return {problem:error instanceof Error ? error.message : String(error)};
  } finally {
    deadline.abort();
  }
}

const fingerprint = (file: string): string => createHash("sha256").update(readFileSync(file)).digest("hex");

/** 📂 Read a retained closure only while every recorded source still matches. */
export function sidecarRuntimeKeptV1(file: string, entries: readonly string[]): ReadonlySet<string> | undefined {
  try {
    const record = JSON.parse(readFileSync(file,"utf8")) as Record<string,unknown>;
    const paths = Object.keys(record);
    if (!entries.every(entry => Object.hasOwn(record,entry))) return;
    if (!paths.every(path => isAbsolute(path) && fingerprint(path) === record[path])) return;
    return new Set(paths);
  } catch {
    return undefined;
  }
}

/** 📝 Publish a complete closure record after reading every contributing source. */
export function sidecarRuntimeKeepV1(file: string, files: ReadonlySet<string>): void {
  const temporary = `${file}.${randomUUID()}`;
  try {
    const record = Object.fromEntries([...files].sort().map(path => [path,fingerprint(path)]));
    mkdirSync(dirname(file),{recursive:true});
    writeFileSync(temporary,JSON.stringify(record),{flag:"wx"});
    renameSync(temporary,file);
  } catch {
    rmSync(temporary,{force:true});
  }
}
