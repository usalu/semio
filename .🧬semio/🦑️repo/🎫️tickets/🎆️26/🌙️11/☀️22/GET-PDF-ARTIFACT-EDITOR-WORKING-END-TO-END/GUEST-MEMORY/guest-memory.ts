/** 🧮️ Measures the WebAssembly linear memory of the PDF editor plugin while it opens and saves generated PDFs, through the real host stack. */
import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const TICKET = resolve(import.meta.dir, "..");
const REPO = resolve(TICKET, "../../../../../../..");
const OUTPUT = join(TICKET, "🗑️generated", "guest-memory");
const ENGINE = join(REPO, "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine");
const PLUGIN_ID = "stdio-pdf";
const APP_ID = "s.stdio.pdf@1.7/*#editor";
const MIB = 1024 * 1024;

/** 🖼️ Twin of the Rust test helper `large_image_file`: one incompressible RGB image per page, under a resource name unique in the file. */
function imageFile(targetBytes: number): Uint8Array {
  const overhead = 700;
  const pages = Math.max(1, Math.floor(targetBytes / (3 * MIB)));
  const side = Math.floor(Math.sqrt((targetBytes / pages - 2 * overhead) / 3));
  let state = 0x9e3779b97f4a7c15n;
  const mask = (1n << 64n) - 1n;
  return pdf(pages, (page) => {
    const samples = new Uint8Array(side * side * 3);
    const words = new DataView(new ArrayBuffer(8));
    for (let at = 0; at < samples.length; at += 8) {
      state = (state ^ (state << 13n)) & mask;
      state ^= state >> 7n;
      state = (state ^ (state << 17n)) & mask;
      words.setBigUint64(0, state, true);
      samples.set(new Uint8Array(words.buffer, 0, Math.min(8, samples.length - at)), at);
    }
    const first = 3 + page * 3;
    return [
      { head: `<< /Type /Page /Parent 2 0 R /MediaBox [0 0 300 300] /Resources << /XObject << /Im${page} ${first + 1} 0 R >> >> /Contents ${first + 2} 0 R >>` },
      { head: `<< /Type /XObject /Subtype /Image /Width ${side} /Height ${side} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Length ${samples.length} >>`, body: samples },
      paint(`q 300 0 0 300 0 0 cm /Im${page} Do Q`),
    ];
  });
}

/** 📝️ Text-heavy file: uncompressed content streams of short show-text operators, no images, one font shared by all pages. */
function textFile(targetBytes: number): Uint8Array {
  const lines = 56;
  const words = "measured linear memory of the portable document editor phase by phase".split(" ");
  const content = (page: number) => {
    let text = "BT /F1 10 Tf 12 TL 40 760 Td\n";
    for (let line = 0; line < lines; line++) text += `(${page}.${line} ${Array.from({ length: 12 }, (_, at) => words[(page + line * 7 + at * 3) % words.length]).join(" ")}) Tj T*\n`;
    return new TextEncoder().encode(text + "ET");
  };
  const pages = Math.max(1, Math.floor(targetBytes / (content(0).length + 320)));
  return pdf(pages, (page) => {
    const first = 3 + page * 3, body = content(page);
    return [
      { head: `<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Resources << /Font << /F1 5 0 R >> >> /Contents ${first + 1} 0 R >>` },
      { head: `<< /Length ${body.length} >>`, body },
      { head: page === 0 ? "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>" : "null" },
    ];
  });
}

type PdfObject = { head: string; body?: Uint8Array };

function paint(operators: string): PdfObject {
  return { head: `<< /Length ${operators.length} >>`, body: new TextEncoder().encode(operators) };
}

function pdf(pages: number, objectsOf: (page: number) => PdfObject[]): Uint8Array {
  const parts: Uint8Array[] = [], offsets: number[] = [];
  const encoder = new TextEncoder();
  let length = 0;
  const push = (bytes: Uint8Array) => { parts.push(bytes); length += bytes.length; };
  const put = ({ head, body }: PdfObject) => {
    offsets.push(length);
    push(encoder.encode(`${offsets.length} 0 obj\n${head}\n`));
    if (body) { push(encoder.encode("stream\n")); push(body); push(encoder.encode("\nendstream\n")); }
    push(encoder.encode("endobj\n"));
  };
  push(encoder.encode("%PDF-1.7\n"));
  put({ head: "<< /Type /Catalog /Pages 2 0 R >>" });
  put({ head: `<< /Type /Pages /Count ${pages} /Kids [${Array.from({ length: pages }, (_, page) => `${3 + page * 3} 0 R`).join(" ")}] >>` });
  for (let page = 0; page < pages; page++) objectsOf(page).forEach(put);
  const start = length;
  push(encoder.encode(`xref\n0 ${offsets.length + 1}\n0000000000 65535 f \n${offsets.map((offset) => `${String(offset).padStart(10, "0")} 00000 n \n`).join("")}`));
  push(encoder.encode(`trailer\n<< /Size ${offsets.length + 1} /Root 1 0 R >>\nstartxref\n${start}\n%%EOF\n`));
  const file = new Uint8Array(length);
  let at = 0;
  for (const part of parts) { file.set(part, at); at += part.length; }
  return file;
}

const memories: WebAssembly.Memory[] = [];
const linearBytes = () => memories.reduce((sum, memory) => sum + memory.buffer.byteLength, 0);

function captureMemories(): void {
  const instantiate = WebAssembly.instantiate.bind(WebAssembly);
  (WebAssembly as { instantiate: unknown }).instantiate = async (source: never, imports: never) => {
    const result: any = await instantiate(source, imports);
    const instance: WebAssembly.Instance = result.instance ?? result;
    for (const value of Object.values(instance.exports)) if (value instanceof WebAssembly.Memory && !memories.includes(value)) memories.push(value);
    return result;
  };
}

type Sample = { at: number; memory: number; kind: string; detail: string };
const samples: Sample[] = [];
const marks: { name: string; sample: number; memory: number; seconds: number }[] = [];
const started = performance.now();
const stages = new Set<string>();
const STAGE_NAMES = /(?:allocate-file|prepare-file|transfer-file|stash-file|allocate-lift|retire-preparation|reference-file|retire-lift|reference-lift|transfer-lift|close-positions|digest-graph|retained-command-[a-z-]+|framework-reserved-[a-z-]+|typed-command-[a-z-]+|member-open\.[a-z]+|natural-[a-z-]+)/g;

function mark(name: string): void {
  marks.push({ name, sample: samples.length, memory: linearBytes(), seconds: (performance.now() - started) / 1000 });
  console.log(`[mark] ${name}: ${(linearBytes() / MIB).toFixed(1)} MiB at ${marks.at(-1)!.seconds.toFixed(1)} s (turn ${samples.length})`);
}

function describeReply(value: any): string {
  if (value === null || typeof value !== "object") return "";
  const parts: string[] = [];
  const ingress = value.commandIngress;
  if (ingress && ingress.tag !== "idle") parts.push(`${ingress.tag}${ingress.val?.phase ? `:${ingress.val.phase}:${ingress.val.result}` : ""}`);
  if (value.status?.tag) parts.push(String(value.status.tag));
  if (typeof value.status === "string") parts.push(value.status);
  for (const patch of process.env.GUEST_MEMORY_DUMP ? (value.uiPatches ?? []) : []) parts.push(`patch ${[...new Set(JSON.stringify(patch, (_, item) => typeof item === "bigint" ? String(item) : item instanceof Uint8Array ? new TextDecoder().decode(item) : item).match(/[A-Za-z][A-Za-z .:%-]{5,}/g) ?? [])].join(",").slice(0, 600)}`);
  for (const effect of value.effects ?? []) {
    parts.push(`effect:${effect.tag}`);
    const payload = effect.val?.payload;
    if (payload instanceof Uint8Array && process.env.GUEST_MEMORY_DUMP) parts.push(new TextDecoder().decode(payload).replace(/[^ -~]+/g, " ").slice(0, 400));
    if (payload instanceof Uint8Array) for (const [name] of new TextDecoder().decode(payload).matchAll(STAGE_NAMES)) { stages.add(name); parts.push(name); }
  }
  if (value.status === "failed" && value.value instanceof Uint8Array) parts.push(`job-fault ${new TextDecoder().decode(value.value).replace(/[^ -~]+/g, " ").slice(0, 300)}`);
  if (value.progress instanceof Uint8Array && value.progress.length) for (const [name] of new TextDecoder().decode(value.progress).matchAll(STAGE_NAMES)) { stages.add(name); parts.push(name); }
  return parts.join(" ");
}

/** 🧵️ Runs the built shard worker on this thread behind a `Worker`-shaped door, so the guest's memory object stays readable. */
async function installShardWorker(modules: string): Promise<void> {
  const listeners: ((event: { data: unknown }) => void)[] = [];
  let peer: { onmessage?: (event: { data: unknown }) => void } | undefined;
  const queue: unknown[] = [];
  const scope = {
    location: { href: pathToFileURL(join(modules, "🧵️shard", "🟨️shard-worker.js")).href, search: "" },
    addEventListener: (type: string, listener: (event: { data: unknown }) => void) => { if (type === "message") listeners.push(listener); },
    removeEventListener: () => {},
    postMessage: (message: any) => {
      if (message?.kind === "result" || message?.kind === "error" || message?.requestId !== undefined) {
        samples.push({ at: performance.now() - started, memory: linearBytes(), kind: String(message.kind), detail: message.kind === "error" ? String(message.error?.message ?? message.message ?? "").slice(0, 300) : describeReply(message.value) });
      }
      setImmediate(() => peer?.onmessage?.({ data: message }));
    },
  };
  Object.defineProperty(globalThis, "self", { value: scope, configurable: true, writable: true });
  Object.defineProperty(globalThis.navigator, "hardwareConcurrency", { value: 2, configurable: true });
  class ShardWorker {
    onmessage?: (event: { data: unknown }) => void;
    onerror?: unknown;
    onmessageerror?: unknown;
    constructor() { peer = this; }
    postMessage(message: unknown) { setImmediate(() => { for (const listener of listeners) listener({ data: message }); }); }
    addEventListener() {}
    removeEventListener() {}
    terminate() {}
  }
  (globalThis as any).Worker = ShardWorker;
  await import(pathToFileURL(join(modules, "🧵️shard", "🟨️shard-worker.js")).href);
}

function sourceRevision(modules: string): Record<string, unknown> {
  const core = join(modules, "📘️stdio-pdf", "semio_hub_stdio_pdf_1_7_editors_component.core.wasm");
  const bytes = readFileSync(core);
  return { core, bytes: bytes.length, sha256: createHash("sha256").update(bytes).digest("hex"), modified: Bun.file(core).lastModified ? new Date(Bun.file(core).lastModified).toISOString() : null };
}

async function measure(modules: string, shape: "image" | "text", mib: number): Promise<void> {
  captureMemories();
  await installShardWorker(modules);
  const { loadPluginModule } = await import(join(ENGINE, "🧱️elements/🔌️PluginRuntime/🧩️module-loader/🟦️.ts"));
  const { downloadDeclaredMediaFileV1, declaredNaturalMediaFileExportV1 } = await import(join(ENGINE, "🎬️media/📤️file/🟦️.ts"));
  const { naturalFileFormatV1 } = await import(join(ENGINE, "🧱️elements/🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts"));
  const source = (shape === "image" ? imageFile : textFile)(Math.round(mib * MIB));
  writeFileSync(join(OUTPUT, `${shape}-${mib}.pdf`), source);
  const timeline = () => {
    const rows: [number, number, string][] = [];
    samples.forEach((sample, at) => {
      const step = sample.detail.replace(/\x00/g, "").replace(/natural-source-ack:page:\w+/, "natural-source-ack:page").slice(0, process.env.GUEST_MEMORY_DUMP ? 900 : 160);
      const previous = rows.at(-1);
      if (!previous || previous[2] !== step || previous[1] !== +(sample.memory / MIB).toFixed(3)) rows.push([at, +(sample.memory / MIB).toFixed(3), step]);
    });
    return rows.slice(0, 40000);
  };
  const report: Record<string, unknown> = { shape, requestedMiB: mib, sourceBytes: source.length, module: sourceRevision(modules), bun: Bun.version };
  const save = () => writeFileSync(join(OUTPUT, `${shape}-${mib}${suffix()}.json`), JSON.stringify({ ...report, peakBytes: Math.max(0, ...samples.map((sample) => sample.memory), linearBytes()), stages: [...stages], marks, turns: samples.length, growth: samples.filter((sample, at) => at === 0 || sample.memory !== samples[at - 1]!.memory), timeline: timeline() }));
  let step = "load-module";
  try {
    const handle = await loadPluginModule(PLUGIN_ID, pathToFileURL(join(modules, "📘️stdio-pdf", "🌉️bridge.js")).href);
    mark("module-loaded");
    step = "create-app";
    const app = handle.manifest.apps.find((candidate: { id: string }) => candidate.id === APP_ID);
    const format = naturalFileFormatV1(app);
    if (!format) throw new Error("the editor declares no natural file format");
    const instance = await handle.createApp(APP_ID, { tag: "natural-source", val: { declaration: format, extent: source.length } });
    mark("editor-born");
    step = "open";
    let received = false;
    await handle.openNaturalSource(instance, format, new Blob([source]), new AbortController().signal, (completed: number, total: number) => {
      if (!received && completed === total - 1) { received = true; mark("source-received"); }
      else if (completed === total) mark("publication-accepted");
    });
    mark("open-returned");
    step = "settle";
    await Bun.sleep(1500);
    mark("open-settled");
    step = "identity";
    report.identity = await handle.readAppDocumentIdentity(instance).then((identity: any) => ({ parent: identity.parent_document_id, revision: String(identity.base_revision) }));
    step = "save-natural-file";
    const declaration = declaredNaturalMediaFileExportV1(app, format, `saved${format.extension}`);
    report.exportRoute = declaration ? "segmented" : "media-out";
    let written = 0;
    try {
      if (process.env.GUEST_MEMORY_EXPORT === "media-out") throw new Error("segmented export skipped on request");
      if (!declaration) throw new Error("no declared segmented export");
      const delivered = await downloadDeclaredMediaFileV1({ instanceId: instance, declaration, port: handle, signal: new AbortController().signal, current: () => true, progress: () => {}, yieldTurn: () => new Promise<void>((done) => setImmediate(done)), sinkFactory: async () => ({ write: async (chunk: Uint8Array) => { written += chunk.length; }, close: async () => {}, abort: async () => {} }) });
      if (!delivered) throw new Error("segmented export delivered nothing");
    } catch (error) {
      report.segmentedError = String((error as Error)?.message ?? error);
      mark("segmented-export-failed");
      report.exportRoute = "media-out";
      const artifact = await handle.exportAppMedia(instance, "artifact:native");
      if (!artifact) throw new Error("media-out returned nothing");
      written = artifact.data.length;
    }
    report.savedBytes = written;
    report.jobFaults = [...new Set(samples.map((sample) => sample.detail).filter((detail) => detail.includes("job-fault")))].slice(0, 5);
    mark("file-saved");
    step = "read-document-archive";
    try {
      const archive = await handle.readAppDocumentArchive(instance, new AbortController().signal, () => {});
      report.documentPackBytes = archive instanceof Uint8Array ? archive.length : (archive?.parent_pack?.length ?? null);
      mark("document-pack-exported");
    } catch (error) {
      report.documentPackError = String((error as Error)?.message ?? error);
      mark("document-pack-failed");
    }
    report.outcome = "ok";
  } catch (error) {
    report.outcome = "failed";
    report.failedStep = step;
    report.error = String((error as Error)?.stack ?? error).slice(0, 2000);
    mark(`failed-${step}`);
  }
  save();
  console.log(JSON.stringify({ ...report, module: undefined, peakMiB: +(Math.max(linearBytes()) / MIB).toFixed(1), turns: samples.length }));
  process.exit(report.outcome === "ok" ? 0 : 1);
}

const suffix = () => (process.env.GUEST_MEMORY_EXPORT ? `-${process.env.GUEST_MEMORY_EXPORT}` : "");

function availableGiB(): number {
  if (process.platform !== "darwin") return require("node:os").freemem() / 1024 ** 3;
  const percent = /free percentage: (\d+)%/.exec(Bun.spawnSync(["memory_pressure"]).stdout.toString());
  return percent ? (require("node:os").totalmem() * Number(percent[1])) / 100 / 1024 ** 3 : 0;
}

/** 📏️ Finds the largest source this build's guest admits, by offering only the extent: the first page is never read. */
async function ceiling(modules: string): Promise<void> {
  captureMemories();
  await installShardWorker(modules);
  const { loadPluginModule } = await import(join(ENGINE, "🧱️elements/🔌️PluginRuntime/🧩️module-loader/🟦️.ts"));
  const { naturalFileFormatV1 } = await import(join(ENGINE, "🧱️elements/🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts"));
  const handle = await loadPluginModule(PLUGIN_ID, pathToFileURL(join(modules, "📘️stdio-pdf", "🌉️bridge.js")).href);
  const format = naturalFileFormatV1(handle.manifest.apps.find((candidate: { id: string }) => candidate.id === APP_ID));
  const admits = async (extent: number): Promise<string> => {
    const instance = await handle.createApp(APP_ID, { tag: "natural-source", val: { declaration: format, extent } });
    const probe = { size: extent, slice: () => { throw new Error("probe.admitted"); } } as unknown as Blob;
    const answer = await handle.openNaturalSource(instance, format, probe, new AbortController().signal, () => {}).then(() => "published", (error: Error) => error.message);
    await handle.destroyApp(instance).catch(() => {});
    return answer;
  };
  const offer = async (extent: number) => {
    const answer = await admits(extent).catch((error: Error) => error.message);
    console.log(`[ceiling] ${extent} bytes: ${answer.slice(0, 200)}`);
    return answer.includes("probe.admitted");
  };
  let low = 1, high = 256 * MIB + 1;
  while (high - low > 1) {
    const middle = Math.floor((low + high) / 2);
    if (await offer(middle)) low = middle; else high = middle;
  }
  console.log(`[ceiling] largest admitted extent: ${low} bytes`);
  process.exit(0);
}

const [modules, ...rest] = process.argv.slice(2);
if (!modules || rest.length === 0) throw new Error("usage: bun guest-memory.ts <modules directory> <size in MiB | text:size …>");
mkdirSync(OUTPUT, { recursive: true });
if (rest[0] === "--ceiling") await ceiling(resolve(modules));
else if (rest[0] === "--one") {
  const [shape, mib] = [rest[1] as "image" | "text", Number(rest[2])];
  await measure(resolve(modules), shape, mib);
} else {
  const limit = Number(process.env.GUEST_MEMORY_TIMEOUT_SECONDS ?? 600);
  for (const argument of rest) {
    const [shape, mib] = argument.startsWith("text:") ? ["text", argument.slice(5)] : ["image", argument];
    const free = availableGiB();
    if (free < 4) { console.log(`skipped ${shape} ${mib} MiB: only ${free.toFixed(1)} GiB available`); continue; }
    console.log(`== ${shape} ${mib} MiB (${free.toFixed(1)} GiB available)`);
    const child = Bun.spawn([process.execPath, import.meta.path, resolve(modules), "--one", shape!, mib!], { cwd: REPO, stdout: "pipe", stderr: "pipe" });
    const timer = setTimeout(() => child.kill(), limit * 1000);
    const [out, errors, code] = await Promise.all([new Response(child.stdout).text(), new Response(child.stderr).text(), child.exited]);
    clearTimeout(timer);
    writeFileSync(join(OUTPUT, `${shape}-${mib}${suffix()}.log`), out + errors);
    console.log(out.split("\n").filter((line) => line.startsWith("[mark]") || line.startsWith("{")).join("\n"));
    console.log(`exit ${code}`);
    if (code !== 0) console.log(errors.slice(-2000));
  }
}
