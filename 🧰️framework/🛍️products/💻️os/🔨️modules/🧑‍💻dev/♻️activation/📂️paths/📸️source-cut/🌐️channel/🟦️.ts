import { isAbsolute, resolve } from "node:path";
import { readViteRuntimeChannelsV1, type ViteRuntimeChannelV1 } from "@semio-tech/repo-lib/dev";
import { validateJsonSchemaSubset } from "@semio-tech/schema-validator-ts";
import type { SourceCutProductIdentityV1 } from "../🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 📸️ Reads bounded cut DATA from the parent-owned channel for this exact source root. */
export async function readSourceCutViteChannelV1(channel: ViteRuntimeChannelV1, sourceRoot: string, request: typeof fetch = fetch, signal?: AbortSignal): Promise<SourceCutProductIdentityV1 & Readonly<{sourceRoot:string;workspaceRoot:string;engineFacet:"default"|"renderer";sourceCutComponent?:"xlsx"}>> {
  const [selected] = readViteRuntimeChannelsV1([channel]);
  if (!selected || selected.name !== "playground-cut-v1" || !isAbsolute(sourceRoot) || resolve(sourceRoot) !== sourceRoot) throw Error("Exact source-cut channel and root required");
  const response = await request(selected.endpoint, {method:"POST",headers:{"x-semio-cut-secret":selected.secret},signal:signal ? AbortSignal.any([signal,AbortSignal.timeout(10000)]) : AbortSignal.timeout(10000),redirect:"error"});
  const length = response.headers.get("content-length"), size = length && /^(0|[1-9][0-9]*)$/u.test(length) ? Number(length) : NaN;
  if (!response.ok || !response.body || !Number.isSafeInteger(size) || size < 1 || size > 4096) throw Error("Held source-cut response required");
  const reader = response.body.getReader(), chunks: Uint8Array[] = []; let total = 0;
  try { for (;;) { const row = await reader.read(); if (row.done) break; total += row.value.byteLength; if (total > size) throw Error("Source-cut response exceeded bound"); chunks.push(row.value); } } finally { reader.releaseLock(); }
  if (total !== size) throw Error("Source-cut response shortened");
  const data: unknown = JSON.parse(new TextDecoder("utf-8", {fatal:true}).decode(Buffer.concat(chunks)));
  if (validateJsonSchemaSubset(schema,data).length || (data as {executionRoot:string}).executionRoot !== sourceRoot || !isAbsolute((data as {workspaceRoot:string}).workspaceRoot) || resolve((data as {workspaceRoot:string}).workspaceRoot)!==(data as {workspaceRoot:string}).workspaceRoot || !isAbsolute((data as {sourceRoot:string}).sourceRoot) || resolve((data as {sourceRoot:string}).sourceRoot)!==(data as {sourceRoot:string}).sourceRoot) throw Error("Exact held source root required");
  const component=(data as {sourceCutComponent?:"xlsx"}).sourceCutComponent;
  return Object.freeze({version:1,sourceRoot:(data as {sourceRoot:string}).sourceRoot,sourceDigest:(data as {sourceDigest:string}).sourceDigest,workspaceRoot:(data as {workspaceRoot:string}).workspaceRoot,engineFacet:(data as {engineFacet:"default"|"renderer"}).engineFacet,...component===undefined?{}:{sourceCutComponent:component}});
}
