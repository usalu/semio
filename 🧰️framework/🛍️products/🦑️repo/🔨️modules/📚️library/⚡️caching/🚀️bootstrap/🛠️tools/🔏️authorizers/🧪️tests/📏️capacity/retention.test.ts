import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, rm, truncate, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { captureNxAuthorizerSourcesV1, nxAuthorizerCapturedImageV1 } from "../../🟦️.ts";
import { nxAuthorizerMemoDirectoriesV1, nxAuthorizerMemoImplementationV1, replayNxAuthorizerMemoV1, type NxAuthorizerMemoV1 } from "../../🧊️memo/🟦️.ts";
import { buildSourceSnapshotRowBytesV1 } from "../../../../../../🏗️build/📥️source/🔏️closure/📏️capacity/🟦️.ts";
import { createNxAuthorizerReadSessionV1, withNxAuthorizerReadSessionV1 } from "../../🔒️read-session/🟦️.ts";
import cases from "./retention.json" with { type: "json" };

const base = process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir();
const workspace = async () => { await mkdir(base, { recursive: true }); return mkdtemp(join(base, "a-")); };

test("capture starts the next required companion ahead of the unneeded read backlog", async () => {
  const root = await workspace();
  try {
    const paths = Array.from({ length: cases.readAhead.files }, (_, i) => `input-${i}.ts`);
    await writeFile(join(root, "entry.ts"), "export {};");
    for (const path of paths) await writeFile(join(root, path), "export {};");
    const opened: string[] = [];
    const result = await captureNxAuthorizerSourcesV1(root, "entry.ts", AbortSignal.timeout(3000), {
      roots: new Map([["entry.ts", paths]]),
      probe: (kind, path) => { if (kind === "read" && path !== "entry.ts") opened.push(path); },
    });
    expect(result.manifest.sources).toHaveLength(paths.length + 1);
    expect(nxAuthorizerCapturedImageV1(result, "entry.ts").toString("utf8")).toBe("export {};");
    expect(opened.indexOf(paths.at(-1)!)).toBeLessThanOrEqual(cases.readAhead.maximumBeforeRequired);
    expect(new Set(opened)).toEqual(new Set(paths));
  } finally { await rm(root, { force: true, recursive: true }); }
});

test.each(cases.memo)("memo replay obeys original source size $bytes", async row => {
  using oracle = new Database(":memory:");
  expect(Boolean(oracle.query<{ allowed: number }, [number, number]>("SELECT ?1 <= ?2 AS allowed").get(row.bytes, cases.maximumFileBytes)!.allowed))
    .toBe(row.allowed);
  const root = await workspace();
  try {
    const path = "entry.ts";
    await writeFile(join(root, path), "");
    await truncate(join(root, path), row.bytes);
    const zero = Buffer.alloc(65536), hash = createHash("sha256");
    for (let remaining = row.bytes; remaining > 0; remaining -= zero.length) hash.update(zero.subarray(0, Math.min(remaining, zero.length)));
    const memo: NxAuthorizerMemoV1 = {
      version: 1, root, entry: path, installed: true, implementation: nxAuthorizerMemoImplementationV1(),
      directories: (await nxAuthorizerMemoDirectoriesV1(root,[path]))!, observations: [], marks: {}, imports: {},
      manifest: { version: 1, mode: "release", entry: path, resolutions: [], sources: [{ path, sha256: hash.digest("hex") }] },
    };
    const replay = await replayNxAuthorizerMemoV1(root, memo, AbortSignal.timeout(3000));
    expect(replay?.get(path)?.byteLength).toBe(row.allowed ? row.bytes : undefined);
  } finally { await rm(root, { force: true, recursive: true }); }
});

test.each(cases.aggregate)("memo replay accounts for aggregate source bytes $files", async row => {
  using oracle = new Database(":memory:");
  expect(Boolean(oracle.query<{ allowed: number }, [number, number, number]>("SELECT ?1 * ?2 <= ?3 AS allowed").get(row.files, cases.maximumFileBytes, cases.maximumSourceBytes)!.allowed))
    .toBe(row.allowed);
  const root = await workspace();
  try {
    const bytes=Buffer.alloc(cases.maximumFileBytes),sha256=createHash("sha256").update(bytes).digest("hex");
    const paths=Array.from({length:row.files},(_,index)=>"body-"+index+".ts");
    const session=createNxAuthorizerReadSessionV1();
    for(const path of paths)session.files.set(join(root,path),Promise.resolve(bytes));
    const memo: NxAuthorizerMemoV1 = {
      version:1,root,entry:paths[0]!,installed:true,implementation:nxAuthorizerMemoImplementationV1(),
      directories:(await nxAuthorizerMemoDirectoriesV1(root,paths))!,observations:[],marks:{},imports:{},shapes:{},
      manifest:{version:1,mode:"release",entry:paths[0]!,resolutions:[],sources:paths.map(path=>({path,sha256}))},
    };
    const replay=await withNxAuthorizerReadSessionV1(session,()=>replayNxAuthorizerMemoV1(root,memo,AbortSignal.timeout(3000)));
    expect(replay?.size).toBe(row.allowed?row.files:undefined);
  } finally { await rm(root,{force:true,recursive:true}); }
});

test.each(cases.encoded)("snapshot manifest row footprint covers escaping and the file size $bytes", row => {
  using oracle = new Database(":memory:");
  const file={path:row.path,sha256:"a".repeat(64),imports:{"./ß🙂.ts":row.path}};
  const actual=oracle.query<{ bytes:number },[string,string,number,string]>("SELECT length(CAST(json_object('path',?,'sha256',?,'size',?,'imports',json(?)) AS BLOB)) AS bytes").get(file.path,file.sha256,row.bytes,JSON.stringify(file.imports))!.bytes;
  expect(buildSourceSnapshotRowBytesV1(file,row.bytes)).toBe(actual);
});
