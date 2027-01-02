import { readFileSync } from "node:fs";
import { Document, NodeIO } from "@gltf-transform/core";
import { DOCUMENT_ORIGINAL_MAXIMUM_BYTES } from "../../../../🛠️ShellHelpers/🗄️document-originals/🟦️.ts";
import { blake3 } from "@noble/hashes/blake3.js";
import { unzipSync } from "three/addons/libs/fflate.module.js";
import { IndexedDbDouble } from "../../../../../../../🏪️store/👷️worker/🧱️blob-cache/🧪️tests/🗄️indexeddb-double/🟦️.ts";
import { guestBlobStore } from "../../../../🔌️PluginRuntime/🛰️runtime-singletons/guest-blob-effect.ts";
import { expect, test } from "bun:test";
import type { BrowserActorMountedDownloadRequestV1 } from "@semio-tech/framework/browser-bundle/action-handoff";
import { applyDownloadMediaExportEffect, retiredDownloadV1 } from "../🟦️.ts";
import { RETAINED_ZIP_PLAN_MEDIA_TYPE } from "../🗜️retained-zip/🟦️.ts";
import retainedFixture from "../🗜️retained-zip/🔣️.json";

type Download = Parameters<typeof applyDownloadMediaExportEffect>[0];

function download(signed: boolean, retireDuringRead = false): { readonly run: () => Promise<unknown>; readonly reads: string[] } {
  let current = true;
  const reads: string[] = [];
  const args = {
    segmentedDownloadAbortRef: { current: new AbortController() },
    uiLocaleRef: { current: "en" },
    showTransientNoticeRef: { current: () => undefined },
    isCurrentEffectOwner: () => current,
    effect: { downloadMediaExport: { filename: "terrain.asc", mimeType: "text/plain", encoding: "semio-segmented-handle-v1:identity", data: "91" } },
    baseSession: { pluginId: "gis", instanceId: 17 },
    effectOwner: {
      plugin: {
        takeSegmentedDownloadChunk: async (id: number, operation: bigint) => {
          reads.push(`local:${id}:${operation}`);
          return undefined;
        },
      },
      ...(signed ? {
        browserActor: {
          current: () => current,
          refresh: () => {},
          takeSegmentedDownloadChunk: async (operation: bigint) => {
            reads.push(`signed:${operation}`);
            if (retireDuringRead) current = false;
            return reads.length === 1 ? new Uint8Array([36, 37]) : undefined;
          },
        },
      } : {}),
    },
  } as unknown as Download;
  return { run: () => applyDownloadMediaExportEffect(args), reads };
}

test("the shell drains a signed export through the actor that published the effect", async () => {
  const signed = download(true);
  await signed.run();
  expect(signed.reads).toEqual(["signed:91", "signed:91"]);
  const local = download(false);
  await local.run();
  expect(local.reads).toEqual(["local:17:91"]);
});

test("owner retirement during a read aborts the download without falling back", async () => {
  const retired = download(true, true);
  await expect(retired.run()).rejects.toThrow("segmented-download-owner-retired");
  expect(retired.reads).toEqual(["signed:91"]);
});

test("the shell reads and acknowledges claimed geometry before closing the original source", async () => {
  const commands: unknown[] = [];
  const args = {
    segmentedDownloadAbortRef: { current: new AbortController() },
    uiLocaleRef: { current: "en" },
    showTransientNoticeRef: { current: () => undefined },
    isCurrentEffectOwner: () => true,
    effect: { downloadMediaExport: { filename: "geometry.ifc", mimeType: "application/ifc", encoding: "semio-claimed-handle-v1:4:2", data: "91" } },
    baseSession: { pluginId: "bim", instanceId: 0 },
    effectOwner: {
      plugin: null,
      browserActor: {
        mountedDownloadStep: async (request: BrowserActorMountedDownloadRequestV1) => {
          commands.push(request);
          return {
            ...request,
            chunk: request.action === "read" ? { offset: request.offset, bytes: [65, 66], outputClosed: true } : null,
            acknowledged: request.action === "acknowledge",
            sourceClosed: request.action === "close",
          };
        },
      },
    },
  };
  await applyDownloadMediaExportEffect(args as unknown as Download);
  expect(commands).toEqual([
    { operationId: "91", generation: "4", offset: "0", length: 0, action: "read" },
    { operationId: "91", generation: "4", offset: "0", length: 2, action: "acknowledge" },
    { operationId: "91", generation: "4", offset: "2", length: 0, action: "close" },
  ]);
});

test.each([false, true])("the shell delivers a retained ZIP with segmented plan %s through its publishing actor", async segmented => {
  const blob = Uint8Array.of(103, 108, 84, 70, 2, 0, 0, 0, 24, 0, 0, 0, 4, 0, 0, 0, 74, 83, 79, 78, 123, 125, 32, 32);
  const hash = Buffer.from(blake3(blob)).toString("hex");
  const url = `semio-blob:${hash}:${blob.length}b`;
  const calls: string[] = [];
  const { operation, pageBytes } = retainedFixture.segmentedPlan;
  const plan = JSON.stringify({ version: 1, revision: "a".repeat(64), entries: [{ path: "catalog.json", text: "{}" }, { path: "meshes/0.glb", reference: url }] });
  const planBytes = new TextEncoder().encode(plan);
  let page = 0;
  let done = 0, finished = 0;
  const progress: [number, number][] = [];
  let delivered: Blob | undefined;
  const originals = { indexedDB: globalThis.indexedDB, document: globalThis.document, window: globalThis.window, create: URL.createObjectURL };
  try {
    globalThis.indexedDB = new IndexedDbDouble().factory;
    await guestBlobStore().pin("test-signed", [{ hash, bytes: blob, mediaType: "application/octet-stream" }]);
    const anchor = { style: {}, click: () => { done += 1; }, remove: () => undefined };
    globalThis.document = { createElement: () => anchor, body: { appendChild: () => undefined } } as never;
    globalThis.window = { setTimeout: () => 0 } as never;
    URL.createObjectURL = (body: Blob) => { delivered = body; return "blob:test-catalog"; };
    await applyDownloadMediaExportEffect({
      segmentedDownloadAbortRef: { current: new AbortController() },
      documentTransferRef: { current: { trackDocumentTransfer: () => ({ signal: new AbortController().signal, progress: (completed: number, total: number) => progress.push([completed, total]), finish: () => { finished++; } }) } },
      uiLocaleRef: { current: "en" },
      showTransientNoticeRef: { current: () => undefined },
      isCurrentEffectOwner: () => true,
      effect: { downloadMediaExport: {
        filename: "signed.zip",
        mimeType: segmented ? RETAINED_ZIP_PLAN_MEDIA_TYPE : "application/zip",
        encoding: segmented ? "semio-segmented-handle-v1:identity" : "retained-zip-v1",
        data: segmented ? operation : plan,
      } },
      baseSession: { pluginId: "block", instanceId: 17 },
      effectOwner: {
        plugin: { queryInstance: async () => { throw new Error("signed query fell back to the local actor"); } },
        browserActor: {
          takeSegmentedDownloadChunk: async (id: bigint) => {
            calls.push(`page:${id}`);
            const at = page++ * pageBytes;
            return at < planBytes.length ? planBytes.subarray(at, at + pageBytes) : undefined;
          },
          queryCurrentByteReference: async (request: string) => {
            calls.push(request);
            return JSON.stringify({ version: 1, incarnation: "4", generation: "5", revision: "a".repeat(64), references: request === "identity" ? [] : [request.slice("semio-blob:".length)] });
          },
        },
      },
    } as unknown as Download);
    expect(calls).toEqual([...(segmented ? [`page:${operation}`, `page:${operation}`] : []), "identity", url, url, "identity"]);
    expect(done).toBe(1);
    expect(finished).toBe(1);
    expect(progress.at(-1)).toEqual([delivered!.size, delivered!.size]);
    expect(anchor).toHaveProperty("download", "signed.zip");
    const archive = unzipSync(new Uint8Array(await delivered!.arrayBuffer()));
    expect(archive["meshes/0.glb"]).toEqual(blob);
  } finally {
    URL.createObjectURL = originals.create;
    globalThis.indexedDB = originals.indexedDB;
    globalThis.document = originals.document;
    globalThis.window = originals.window;
  }
});

test("canceling a retained catalog task disposes it without publishing a download", async () => {
  const blob = Uint8Array.of(103, 108, 84, 70, 2, 0, 0, 0, 24, 0, 0, 0, 4, 0, 0, 0, 74, 83, 79, 78, 123, 125, 32, 32);
  const hash = Buffer.from(blake3(blob)).toString("hex"), url = `semio-blob:${hash}:${blob.length}b`;
  const controller = new AbortController();
  let finished = 0, delivered = 0;
  const previous = { indexedDB: globalThis.indexedDB, document: globalThis.document, window: globalThis.window, create: URL.createObjectURL };
  try {
    globalThis.indexedDB = new IndexedDbDouble().factory;
    await guestBlobStore().pin("cancel-catalog", [{ hash, bytes: blob, mediaType: "application/octet-stream" }]);
    globalThis.document = { createElement: () => ({ style: {}, click: () => { delivered++; }, remove() {} }), body: { appendChild() {} } } as never;
    globalThis.window = { setTimeout: () => 0 } as never;
    URL.createObjectURL = () => "blob:cancel";
    await applyDownloadMediaExportEffect({
      segmentedDownloadAbortRef: { current: new AbortController() },
      documentTransferRef: { current: { trackDocumentTransfer: () => ({ signal: controller.signal, progress: (completed: number) => { if (completed > 0) controller.abort(); }, finish: () => { finished++; } }) } },
      uiLocaleRef: { current: "en" }, showTransientNoticeRef: { current: () => undefined }, isCurrentEffectOwner: () => true,
      baseSession: { pluginId: "block", instanceId: 17 },
      effect: { downloadMediaExport: { filename: "signed.zip", mimeType: "application/zip", encoding: "retained-zip-v1", data: JSON.stringify({ version: 1, revision: "a".repeat(64), entries: [{ path: "catalog.json", text: "{}" }, { path: "meshes/0.glb", reference: url }] }) } },
      effectOwner: { browserActor: { queryCurrentByteReference: async (request: string) => JSON.stringify({ version: 1, incarnation: "4", generation: "5", revision: "a".repeat(64), references: request === "identity" ? [] : [request.slice("semio-blob:".length)] }) } },
    } as unknown as Download);
    expect([finished, delivered]).toEqual([1, 0]);
    expect((await guestBlobStore().get(hash))?.bytes).toEqual(blob);
  } finally {
    URL.createObjectURL = previous.create;
    globalThis.indexedDB = previous.indexedDB;
    globalThis.document = previous.document;
    globalThis.window = previous.window;
  }
});

test("the mounted shell saves the exact source interval through the signed document query", async () => {
  const source = Uint8Array.of(71, 76, 84, 70, 5, 6, 8, 10, 12, 14);
  const hash = Buffer.from(blake3(source)).toString("hex");
  const reference = `${hash}:${source.length}b`, url = `semio-blob:${reference}`, revision = "f1".repeat(32);
  const requests: string[] = [], progress: number[] = [];
  let download: Blob | undefined, finished = 0, clicked = 0;
  const previous = { indexedDB: globalThis.indexedDB, document: globalThis.document, window: globalThis.window, create: URL.createObjectURL };
  try {
    globalThis.indexedDB = new IndexedDbDouble().factory;
    await guestBlobStore().pin("signed-range", [{ hash, bytes: source, mediaType: "application/octet-stream" }]);
    const anchor = { style: {}, click: () => { clicked++; }, remove: () => undefined };
    globalThis.document = { createElement: () => anchor, body: { appendChild: () => undefined } } as never;
    globalThis.window = { setTimeout: () => 0 } as never;
    URL.createObjectURL = (body: Blob) => { download = body; return "blob:test-range"; };
    await applyDownloadMediaExportEffect({
      segmentedDownloadAbortRef: { current: new AbortController() },
      documentTransferRef: { current: { trackDocumentTransfer: () => ({
        signal: new AbortController().signal,
        progress: (done: number) => progress.push(done),
        finish: () => { finished++; },
      }) } },
      uiLocaleRef: { current: "en" },
      showTransientNoticeRef: { current: () => undefined },
      isCurrentEffectOwner: () => true,
      baseSession: { pluginId: "block3d", instanceId: 0 },
      effect: { downloadMediaExport: { filename: "source.sbrep", mimeType: "application/octet-stream",
        encoding: "retained-byte-range-v1", data: JSON.stringify({ version: 1, revision, url, offset: "4", length: "5" }) } },
      effectOwner: {
        plugin: { queryInstance: async () => { throw Error("local instance must not answer"); } },
        browserActor: { queryCurrentByteReference: async (target: string) => {
          requests.push(target);
          return JSON.stringify({ version: 1, incarnation: "4", generation: "5", revision, references: target === "identity" ? [] : [reference] });
        } },
      },
    } as unknown as Download);
    expect(requests).toEqual(["identity", url, url, url]);
    expect(progress).toEqual([0, 5]);
    expect(finished).toBe(1);
    expect(clicked).toBe(1);
    expect(anchor).toHaveProperty("download", "source.sbrep");
    expect(new Uint8Array(await download!.arrayBuffer())).toEqual(source.slice(4, 9));
  } finally {
    URL.createObjectURL = previous.create;
    globalThis.indexedDB = previous.indexedDB;
    globalThis.document = previous.document;
    globalThis.window = previous.window;
  }
});


test("mesh export writes a real GLB without changing its bytes", async () => {
  const shape = {asset:{version:"2.0"},buffers:[{byteLength:36}],bufferViews:[{buffer:0,byteOffset:0,byteLength:36}],accessors:[{bufferView:0,componentType:5126,count:3,type:"VEC3",min:[0,0,0],max:[1,1,0]}],meshes:[{primitives:[{attributes:{POSITION:0}}]}],nodes:[{mesh:0}],scenes:[{nodes:[0]}],scene:0};
  const json=Buffer.from(JSON.stringify(shape)), padded=(json.length+3)&~3;
  const source=new Uint8Array(12+8+padded+8+36), view=new DataView(source.buffer);
  source.set([103,108,84,70]);view.setUint32(4,2,true);view.setUint32(8,source.length,true);view.setUint32(12,padded,true);source.set([74,83,79,78],16);source.fill(32,20,20+padded);source.set(json,20);view.setUint32(20+padded,36,true);source.set([66,73,78,0],24+padded);
  for(const [index,value] of [0,0,0,1,0,0,0,1,0].entries())view.setFloat32(28+padded+index*4,value,true);
  const url = `data:model/gltf-binary;base64,${Buffer.from(source).toString("base64")}`;
  const plan = JSON.stringify({version:1,format:"glb",parts:[{name:"part",url,translation:[0,0,0],rotation:[0,0,0,1],scale:[1,1,1]}]});
  const previous = {document:globalThis.document,window:globalThis.window,create:URL.createObjectURL};
  let delivered:Blob|undefined, clicks=0, current=true, finished=0;
  try {
    const anchor={style:{},click:()=>{clicks++;},remove:()=>undefined};
    globalThis.document={createElement:()=>anchor,body:{appendChild:()=>undefined}} as never;
    globalThis.window={setTimeout:()=>0} as never;
    URL.createObjectURL=(blob:Blob)=>{delivered=blob;return "blob:mesh";};
    const args={segmentedDownloadAbortRef:{current:new AbortController()},uiLocaleRef:{current:"en"},showTransientNoticeRef:{current:()=>undefined},isCurrentEffectOwner:()=>current,effect:{downloadMediaExport:{filename:"mesh.glb",mimeType:"application/vnd.semio.mesh-parts+json",encoding:"identity",data:plan}},baseSession:{pluginId:"block",instanceId:1},effectOwner:{plugin:null},documentTransferRef:{current:{trackDocumentTransfer:()=>({signal:new AbortController().signal,progress:()=>{},finish:()=>{finished++;}})}}} as unknown as Download;
    await applyDownloadMediaExportEffect(args);
    expect(new Uint8Array(await delivered!.arrayBuffer())).toEqual(source);
    expect(clicks).toBe(1);
    expect(finished).toBe(1);
  } finally {globalThis.document=previous.document;globalThis.window=previous.window;URL.createObjectURL=previous.create;}
});

test("mesh export implementation is a dynamic edge of the host effects module", () => {
  const source = readFileSync(new URL("../🟦️.ts", import.meta.url), "utf8");
  const imports = new Bun.Transpiler({ loader: "ts" }).scanImports(source).filter((entry) => entry.path === "./🧊️mesh-parts/🟦️.ts");
  expect(imports.filter((entry) => entry.kind === "import-statement")).toEqual([]);
  expect(source).toContain("await import(\"./🧊️mesh-parts/🟦️.ts\")");
});

type InlineDownloadFixture = {
  filename: string;
  mimeType: string;
  bytes: number;
  encodedPage: number;
  cases: readonly { name: string; outcome: string }[];
};

const inlineFixture: InlineDownloadFixture = JSON.parse(readFileSync(new URL("./inline-base64.json", import.meta.url), "utf8"));

for (const law of inlineFixture.cases) test("large inline glTF download " + law.name, async () => {
  const { filename, mimeType, bytes, encodedPage } = inlineFixture;
  const source = Buffer.alloc(bytes);
  for (let index = 0; index < source.length; index++) source[index] = (index * 37 + (index >>> 8)) & 255;
  let data = source.toString("base64");
  if (law.outcome === "malformed-middle") data = data.slice(0, encodedPage - 4) + "AA==" + data.slice(encodedPage);
  if (law.outcome === "malformed-end") data = data.slice(0, -2) + "B=";
  if (law.outcome === "malformed-length") data = data.slice(0, -1);

  const task = new AbortController();
  const session = new AbortController();
  const tracked: unknown[][] = [];
  const progress: [number, number][] = [];
  const notices: string[] = [];
  let active = true;
  let delivered: Blob | undefined;
  let finished = 0;
  let clicks = 0;
  const previous = { document: globalThis.document, window: globalThis.window, create: URL.createObjectURL };
  const anchor = { style: {}, click: () => { clicks++; }, remove() {} };
  try {
    globalThis.document = { createElement: () => anchor, body: { appendChild() {} } } as never;
    globalThis.window = { setTimeout: () => 0 } as never;
    URL.createObjectURL = (body: Blob) => { delivered = body; return "blob:inline-glb"; };
    const download = applyDownloadMediaExportEffect({
      segmentedDownloadAbortRef: { current: session },
      documentTransferRef: { current: { trackDocumentTransfer: (...parameters: unknown[]) => {
        tracked.push(parameters);
        return {
          signal: task.signal,
          progress: (completed: number, total: number) => {
            progress.push([completed, total]);
            if (completed === 0) return;
            if (law.outcome === "cancel" || (law.outcome === "cancel-final" && completed === total)) task.abort();
            if (law.outcome === "session-cancel") session.abort();
            if (law.outcome.startsWith("retire")) active = false;
            if (law.outcome === "retire-session") session.abort();
          },
          finish: () => { finished++; },
        };
      } } },
      uiLocaleRef: { current: "en" },
      showTransientNoticeRef: { current: (_text: string, _severity: string, code: string) => { notices.push(code); } },
      isCurrentEffectOwner: () => active,
      effect: { downloadMediaExport: { filename, mimeType, encoding: "base64", data } },
      baseSession: { pluginId: "stdio.gltf", instanceId: 7 },
      effectOwner: { plugin: null },
    } as unknown as Download);
    expect(clicks).toBe(0);
    if (law.outcome.startsWith("retire")) {
      const error = await download.catch((error: unknown) => error);
      expect(retiredDownloadV1(error)).toBe(true);
    } else await download;
    expect(tracked).toEqual([[filename, "stdio.gltf", "documentExport"]]);
    expect(finished).toBe(1);
    if (law.outcome === "delivery") {
      expect(progress).toEqual([
        [0, bytes],
        ...Array.from({ length: Math.ceil(data.length / encodedPage) }, (_, index) =>
          [Math.min((index + 1) * encodedPage / 4 * 3, bytes), bytes] as [number, number]),
      ]);
      expect(clicks).toBe(1);
      expect(anchor).toHaveProperty("download", filename);
      expect(delivered?.type).toBe(mimeType);
      expect(Buffer.from(await delivered!.arrayBuffer()).equals(source)).toBe(true);
      expect(notices).toEqual([]);
    } else {
      expect(clicks).toBe(0);
      expect(delivered).toBeUndefined();
      if (law.outcome === "cancel" || law.outcome === "session-cancel" || law.outcome.startsWith("retire")) {
        expect(progress).toEqual([[0, bytes], [encodedPage / 4 * 3, bytes]]);
        expect(notices).toEqual(law.outcome.startsWith("retire") ? [] : ["shell.documentTransfer.export-cancelled"]);
      }
      if (law.outcome === "cancel-final") {
        expect(progress.at(-1)).toEqual([bytes, bytes]);
        expect(notices).toEqual(["shell.documentTransfer.export-cancelled"]);
      }
      if (law.outcome.startsWith("malformed")) expect(notices).toEqual(["shell.documentTransfer.export-failed"]);
    }
  } finally {
    URL.createObjectURL = previous.create;
    globalThis.document = previous.document;
    globalThis.window = previous.window;
  }
});

test("mesh part plans require a canonical authored revision for stored roots", async () => {
  const { decodeMeshPartsV1 } = await import("../🧊️mesh-parts/🟦️.ts");
  const url = "semio-blob:" + "a".repeat(64) + ":16b";
  const plan = (url: string, revision?: string) => JSON.stringify({
    version: 1, format: "glb", revision,
    parts: [{ name: "part", url, translation: [0, 0, 0], rotation: [0, 0, 0, 1], scale: [1, 1, 1] }],
  });
  expect(decodeMeshPartsV1(plan("data:model/gltf+json;base64,e30=")).revision).toBeUndefined();
  expect(() => decodeMeshPartsV1(plan(url))).toThrow("revision-missing");
  expect(() => decodeMeshPartsV1(plan(url, "A".repeat(64)))).toThrow("revision-missing");
  expect(decodeMeshPartsV1(plan(url, "b".repeat(64))).revision).toBe("b".repeat(64));
});

for (const law of ["owned", "unowned", "sibling", "stale", "late", "oversized"] as const) test("mesh parts authority " + law, async () => {
  const fixture = new Document();
  const buffer = fixture.createBuffer();
  const positions = fixture.createAccessor().setType("VEC3")
    .setArray(new Float32Array([0, 0, 0, 1, 0, 0, 0, 1, 0])).setBuffer(buffer);
  const primitive = fixture.createPrimitive().setAttribute("POSITION", positions);
  const node = fixture.createNode().setMesh(fixture.createMesh().addPrimitive(primitive));
  fixture.getRoot().setDefaultScene(fixture.createScene().addChild(node));
  const source = await new NodeIO().writeBinary(fixture);
  const extent = law === "oversized" ? DOCUMENT_ORIGINAL_MAXIMUM_BYTES + 1 : source.length;
  const hash = Buffer.from(blake3(source)).toString("hex");
  const url = `semio-blob:${hash}:${extent}b`;
  const revision = "a".repeat(64);
  const previous = { indexedDB: globalThis.indexedDB, document: globalThis.document, window: globalThis.window, create: URL.createObjectURL };
  const queries: string[] = [];
  let clicks = 0;
  let identityReads = 0;
  let delivered: Blob | undefined;
  try {
    globalThis.indexedDB = new IndexedDbDouble().factory;
    await guestBlobStore().pin("mesh-authority", [{ hash, bytes: source, mediaType: "model/gltf-binary" }]);
    globalThis.document = {
      createElement: () => ({ style: {}, click: () => { clicks += 1; }, remove() {} }),
      body: { appendChild() {} },
    } as never;
    globalThis.window = { setTimeout: () => 0 } as never;
    URL.createObjectURL = (blob: Blob) => { delivered = blob; return "blob:mesh-authority"; };
    const plan = JSON.stringify({
      version: 1, revision, format: "glb",
      parts: [{ name: "part", url, translation: [0, 0, 0], rotation: [0, 0, 0, 1], scale: [1, 1, 1] }],
    });
    const query = async (request: string) => {
      queries.push(request);
      if (request === "identity") identityReads += 1;
      if (request !== "identity" && law === "unowned") return undefined;
      const current = law === "stale" || (law === "late" && identityReads > 1) ? "b".repeat(64) : revision;
      const root = law === "sibling" ? `${"c".repeat(64)}:${extent}b` : url.slice("semio-blob:".length);
      return JSON.stringify({ version: 1, incarnation: "4", generation: "5", revision: current, references: request === "identity" ? [] : [root] });
    };
    await applyDownloadMediaExportEffect({
      segmentedDownloadAbortRef: { current: new AbortController() },
      uiLocaleRef: { current: "en" },
      showTransientNoticeRef: { current: () => undefined },
      isCurrentEffectOwner: () => true,
      effect: { downloadMediaExport: { filename: "mesh.glb", mimeType: "application/vnd.semio.mesh-parts+json", encoding: "identity", data: plan } },
      baseSession: { pluginId: "block", instanceId: 1 },
      effectOwner: { plugin: null, browserActor: { queryCurrentByteReference: query } },
      documentTransferRef: {
        current: { trackDocumentTransfer: () => ({ signal: new AbortController().signal, progress: () => {}, finish: () => {} }) },
      },
    } as unknown as Download);
    expect(clicks).toBe(law === "owned" ? 1 : 0);
    if (law === "owned") expect(Buffer.from(await delivered!.arrayBuffer()).equals(source)).toBe(true);
    if (law === "oversized") expect(queries).toEqual(["identity"]);
  } finally {
    globalThis.indexedDB = previous.indexedDB;
    globalThis.document = previous.document;
    globalThis.window = previous.window;
    URL.createObjectURL = previous.create;
  }
});

test.each([
  { locale: "en", text: "“test.puzzle-catalog.zip” exceeds the 65.0 MiB ZIP export limit." },
  { locale: "de", text: "„test.puzzle-catalog.zip“ überschreitet die ZIP-Exportgrenze von 65,0 MiB." },
])("reports the retained ZIP archive limit before querying the actor in $locale", async ({ locale, text }) => {
  const notices: unknown[][] = [];
  let queried = false, finished = false;
  const args = {
    segmentedDownloadAbortRef: { current: new AbortController() },
    uiLocaleRef: { current: locale },
    showTransientNoticeRef: { current: (...notice: unknown[]) => notices.push(notice) },
    isCurrentEffectOwner: () => true,
    effect: { downloadMediaExport: {
      filename: "test.puzzle-catalog.zip", mimeType: "application/zip", encoding: "retained-zip-v1",
      data: JSON.stringify({ version: 1, revision: "a".repeat(64), entries: [
        { path: "meshes/0.glb", reference: "semio-blob:" + "b".repeat(64) + ":67108864b" },
        { path: "meshes/1.glb", reference: "semio-blob:" + "c".repeat(64) + ":1048576b" },
      ] }),
    } },
    baseSession: { pluginId: "block", instanceId: 17 },
    effectOwner: { browserActor: { queryCurrentByteReference: async () => { queried = true; return undefined; } } },
    documentTransferRef: { current: { trackDocumentTransfer: () => ({
      signal: new AbortController().signal, progress() {}, finish: () => { finished = true; },
    }) } },
  };
  expect(await applyDownloadMediaExportEffect(args as unknown as Download)).toBeNull();
  expect(notices).toEqual([[text, "warning", "shell.documentTransfer.export-size-limit"]]);
  expect(queried).toBe(false);
  expect(finished).toBe(true);
});
