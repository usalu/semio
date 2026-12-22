import { readdir, writeFile } from "node:fs/promises";
import { createReadStream } from "node:fs";
import { createHash } from "node:crypto";
import { isAbsolute, join } from "node:path";
import { chromium } from "playwright";
import { pluginComponentBridgeSource } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🌉️component-bridge-source/🟦️.ts";

const staging = join(import.meta.dir, "🗑️generated", "browser-materialization");
const managed = process.argv.includes("--managed-prototype");
const managedProducts = process.env.SEMIO_REMODEL_PROBE_PRODUCTS;
if (managed && (!managedProducts || !isAbsolute(managedProducts))) throw Error("Absolute managed prototype products root required");
const modulePath = managed ? "/📸️remodel" : "/module";
const vendorPath = managed ? "/🪞️vendor/🤝️bytecode-alliance/🪟️preview2-shim" : "/vendor";
const bridgePath = modulePath + (managed ? "/🌉️bridge.js" : "/probe-bridge.mjs");
let managedReceipt: { rawSha256: string; receiptSha256: string } | undefined;
const emptyClose = process.argv.includes("--editor-close-empty");
const editor = process.argv.includes("--editor") || process.argv.includes("--editor-close") || emptyClose;
const editorClose = process.argv.includes("--editor-close");
const closeVariant = process.argv.includes("--one-surface") ? "one-surface" : process.argv.includes("--import-only") ? "import-only" : undefined;
if (closeVariant && !editorClose) throw Error("Close variant requires --editor-close");
const picker = process.argv.includes("--editor-picker");
const jpeg = process.argv.includes("--editor-jpeg");
const aviWitness = process.argv.includes("--editor-avi-witness");
const aviBarrier = process.argv.includes("--editor-avi-surface-barrier");
const aviPairTerminal = process.argv.includes("--editor-avi-pair-terminal");
const aviStreamTerminal = process.argv.includes("--editor-avi-stream-terminal");
const aviTerminal = aviPairTerminal || aviStreamTerminal;
const aviPair = process.argv.includes("--editor-avi-pair-reverse") ? "reverse" : aviPairTerminal || process.argv.includes("--editor-avi-pair") ? "normal" : undefined;
const aviStreaming = aviWitness || aviBarrier || aviStreamTerminal || !!aviPair || process.argv.includes("--editor-avi-stream");
const aviFallback = process.argv.includes("--editor-avi-fallback");
const examples = process.argv.includes("--editor-examples");
const orbitFinalize = process.argv.includes("--editor-orbit-finalize");
const orbitRun = process.argv.includes("--editor-orbit-run") || orbitFinalize;
const read = process.argv.includes("--editor-read");
const negative = process.argv.includes("--editor-unregistered");
const editorMode = aviStreaming ? "avi-stream" : aviFallback ? "avi-fallback" : jpeg ? "jpeg" : orbitFinalize ? "orbit-finalize" : orbitRun ? "orbit-run" : examples ? "examples" : negative ? "negative" : read ? "read" : picker ? "picker" : emptyClose ? "editor-close-empty" : editorClose ? "editor-close" : editor ? "editor" : undefined;
const traceClock = process.argv.includes("--clock-trace");
const traceRuntime = process.argv.includes("--runtime-diagnostics");
const traceCloseTurns = process.argv.includes("--trace-close-turns");
const requireCausalOwner = process.argv.includes("--require-causal-owner");
if (requireCausalOwner && (!managed || !orbitFinalize)) throw Error("The causal-owner check requires a managed finalization probe");
const reportName = aviWitness ? "isolated-editor-avi-single-frame.json" : aviPair ? `isolated-editor-avi-pair-${aviPair}${aviTerminal ? "-terminal" : ""}.json` : aviBarrier ? "isolated-editor-avi-surface-barrier.json" : aviStreamTerminal ? "isolated-editor-avi-stream-terminal.json" : aviStreaming ? "isolated-editor-avi-stream.json" : aviFallback ? "isolated-editor-avi-fallback.json" : jpeg ? "isolated-editor-jpeg.json" : orbitFinalize ? "isolated-editor-orbit-finalize.json" : orbitRun ? "isolated-editor-orbit-run.json" : examples ? "isolated-editor-examples.json" : negative ? "isolated-editor-unregistered.json" : read ? "isolated-editor-read.json" : picker ? "isolated-editor-picker.json" : emptyClose ? "isolated-editor-close-empty.json" : editorClose ? `isolated-editor-typed-ack-close${closeVariant ? "-" + closeVariant : ""}.json` : editor ? "isolated-editor.json" : "isolated-guest.json";
const report = join(staging, reportName.replace(/\.json$/u, (traceClock ? "-clock" : "") + (traceRuntime ? "-runtime" : "") + (managed ? "-managed" : "") + (traceCloseTurns ? "-close-turns" : "") + ".json"));
const started = performance.now();
const progress: string[] = [];
let orbitLogCount = 0;
let aviLogCount = 0;
const runtimeTrace: string[] = [];
const diagnose = process.argv.includes("--diagnose");
try {
  const build = await Bun.build({
    entrypoints: [join(import.meta.dir, "🧪️browser-remodel-guest-web.ts")],
    target: "browser",
    format: "esm",
    define: { "import.meta.vitest": "undefined" },
    plugins: [{
      name: "external-test-modules",
      setup(builder) {
        builder.onResolve({ filter: /🧪️tests\//u }, ({ path }) => ({ path, external: true }));
      },
    }],
  });
  if (!build.success || build.outputs.length !== 1) throw Error("Browser probe did not bundle");
  const guestProbeSource = await build.outputs[0].text();
  if (!managed) {
  let bridge = pluginComponentBridgeSource("remodel");
  bridge = bridge.replace('if (jobsStarted) await fundedJob(undefined, (funds) => funds.close(jobs), true);', 'if (jobsStarted) { console.debug("[DEBUG] close-jobs-start"); await fundedJob(undefined, (funds) => funds.close(jobs), true); console.debug("[DEBUG] close-jobs-end"); }');
  bridge = bridge.replace('let previousCloseWasEmpty = false;', 'let previousCloseWasEmpty = false; let closeTraceCount = 0;');
  bridge = bridge.replace('const call = await receiveContext("closeActorContext");', 'const call = await receiveContext("closeActorContext"); if (++closeTraceCount <= 4 || closeTraceCount % 256 === 0) console.debug("[DEBUG] close-context " + closeTraceCount + " " + JSON.stringify(call, (_, value) => typeof value === "bigint" ? value.toString() : value));');
  if (diagnose) {
    for (const [call, name] of [
      ['await receiveContext("admitActorContext")', "admit-context"],
      ["await reactor.admitActorInput(wireBytes, originalContextBudgetWit(turn))", "admit-input"],
      ["await reactor.poll(slice)", "poll-reactor"],
    ]) {
      if (bridge.split(call).length !== 2) throw Error("Expected one bridge " + name + " call");
      const expression = call.slice("await ".length);
      bridge = bridge.replace(call, `await (console.debug("[DEBUG] Guest probe ${name}:start"), ${expression}.then(result => { console.debug("[DEBUG] Guest probe ${name}:returned"); return result; }))`);
    }
  }
  await writeFile(join(staging, "module", "probe-bridge.mjs"), bridge);
  }
  const assets = new Map<string, string>();
  if (editor || negative) assets.set("/frame.png", join(import.meta.dir, "../../../../../../../✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/📷️two-by-two.png"));
  if (jpeg) {
    const path = join(import.meta.dir, "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧾️document/📚️examples/🎬️demo/🖼️assets/🖼️.jpg");
    const bytes = new Uint8Array(await Bun.file(path).arrayBuffer());
    const hash = createHash("sha256").update(bytes).digest("hex");
    if (bytes.length !== 801 || hash !== "3cafb1f9cf4f1ac372f1740dfc1b018ce389e502fd8285bfe0481d1698471119") throw Error("JPEG fixture byte identity mismatch");
    assets.set("/frame.jpg", path);
  }
  if (aviFallback || aviStreaming) {
    const path = join(import.meta.dir, "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📼️avi/🏅️standards/🔖️1.0/🪆️subsets/🎛️hdrl/🧪️tests/🧫️fixtures/🎬️.avi");
    const bytes = new Uint8Array(await Bun.file(path).arrayBuffer());
    const hash = createHash("sha256").update(bytes).digest("hex");
    if (bytes.length !== 766_968 || hash !== "8c3d31a9b824b7039eec376af2497148029118cf627450b4d42c631bbae06869") throw Error("AVI fixture byte identity mismatch");
    const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
    const tag = (offset: number) => String.fromCharCode(...bytes.subarray(offset, offset + 4));
    let inputFrames = 0;
    const walk = (start: number, end: number, inMovi: boolean): void => {
      for (let cursor = start; cursor + 8 <= end;) {
        const name = tag(cursor), size = view.getUint32(cursor + 4, true), data = cursor + 8, next = data + size;
        if (next > end || next < data) throw Error("AVI RIFF chunk bounds invalid");
        if ((name === "RIFF" || name === "LIST") && size >= 4) walk(data + 4, next, inMovi || tag(data) === "movi");
        else if (inMovi && (name === "00dc" || name === "00db")) inputFrames++;
        cursor = next + (size & 1);
      }
    };
    walk(0, bytes.length, false);
    if (inputFrames !== 45) throw Error("AVI fixture does not contain 45 movi frame chunks: " + inputFrames);
    assets.set("/fixture.avi", path);
    if (aviWitness) assets.set("/witness.jpg", join(import.meta.dir, "🗑️generated", "avi-missing-frame-1.jpg"));
  }
  const moduleDirectory = managed ? join(managedProducts!, "modules", modulePath) : join(staging, "module");
  const vendorDirectory = managed ? join(managedProducts!, "modules", vendorPath) : join(staging, "vendor");
  for (const [prefix, directory] of [[modulePath, moduleDirectory], [vendorPath, vendorDirectory]] as const) {
    for (const file of await readdir(directory)) {
      if (/\.(?:m?js|wasm)$/u.test(file)) assets.set(prefix + "/" + file, join(directory, file));
    }
  }
  if (managed) {
    const { admitTranspileReceiptV1, verifyPublishedCoresV1 } = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧾️transpile-receipt/🟦️.ts");
    const receiptName = "🧾️receipt.json";
    const receiptText = await Bun.file(join(moduleDirectory, receiptName)).text();
    const component = JSON.parse(receiptText);
    if (requireCausalOwner) {
      const { parseComponentSourcesV1 } = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts");
      const source = "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎛️artifact-editor/🦀️.rs";
      const closure = parseComponentSourcesV1(await Bun.file(join(moduleDirectory, "🧾️sources.json")).text());
      const live = createHash("sha256").update(await Bun.file(source).bytes()).digest("hex");
      if (closure.sourceTreeDigest !== component.sourceTreeDigest || !closure.rows.some(([path, digest]) => path === source && digest === live))
        throw Error("The published Remodel guest does not include the current causal document owner");
    }
    const transpile = admitTranspileReceiptV1(await Bun.file(join(moduleDirectory, "🧾️transpile.json")).json());
    const receiptSha256 = createHash("sha256").update(receiptText).digest("hex");
    if (component.pluginId !== "remodel" || component.profile !== "prototype" || transpile.rawComponentSha256 !== component.wasmSha256 || transpile.componentReceiptSha256 !== receiptSha256)
      throw Error("Managed Remodel prototype receipt identity disagrees");
    const cores = [...assets].filter(([url]) => url.endsWith(".wasm"));
    const measured = [];
    for (const [url, path] of cores) {
      const hash = createHash("sha256");
      let bytes = 0;
      for await (const chunk of createReadStream(path)) { hash.update(chunk); bytes += chunk.length; }
      measured.push({ path: url.slice(modulePath.length + 1), sha256: hash.digest("hex"), bytes });
    }
    verifyPublishedCoresV1(transpile, measured);
    assets.set(modulePath + "/" + receiptName, join(moduleDirectory, receiptName));
    managedReceipt = { rawSha256: component.wasmSha256, receiptSha256 };
    if (traceCloseTurns) {
      const printed = join(staging, "managed-close-turns.mjs");
      const source = await Bun.file(join(moduleDirectory, "🌉️bridge.js")).text();
      const closeCall = 'const call = await receiveContext("closeActorContext");';
      if (source.split(closeCall).length !== 2) throw Error("Exact published bridge close call required");
      const observation = ' if (closeTurns <= 8 || closeTurns % 1024 === 0) console.debug("[DEBUG] close-context " + closeTurns + " " + JSON.stringify(call, (_, value) => typeof value === "bigint" ? value.toString() : value));';
      await writeFile(printed, source.replace(closeCall, closeCall + observation));
      assets.set(bridgePath, printed);
    }
  }
  const server = Bun.serve({
    hostname: "127.0.0.1",
    port: 0,
    fetch(request) {
      const path = decodeURIComponent(new URL(request.url).pathname);
      if (path === "/") return new Response("<title>Remodel guest probe</title>", { headers: { "content-type": "text/html" } });
      if (path === "/guest-probe.js") return new Response(guestProbeSource, { headers: { "content-type": "text/javascript" } });
      const file = assets.get(path);
      if (!file) return new Response("Unknown probe asset", { status: 404 });
      const contentType = path.endsWith(".wasm") ? "application/wasm" : path.endsWith(".png") ? "image/png" : path.endsWith(".jpg") ? "image/jpeg" : path.endsWith(".avi") ? "video/x-msvideo" : path.endsWith(".json") ? "application/json" : "text/javascript";
      return new Response(Bun.file(file), { headers: { "content-type": contentType } });
    },
  });
  try {
    const browser = await chromium.launch({
      channel: "chrome",
      headless: true,
      timeout: 8_000,
      args: diagnose ? ["--js-flags=--liftoff-only --wasm-lazy-compilation"] : [],
    });
    try {
      const page = await browser.newPage();
      page.on("console", (message) => {
        const text = message.text();
        if (text.startsWith("[DEBUG] ") || text.startsWith("[actor] ")) {
          if ((!orbitRun || !text.includes("Guest probe orbit-run-drive") || ++orbitLogCount % 64 === 0) && (!(aviFallback || aviStreaming) || !text.includes("Guest probe avi-") || ++aviLogCount % 64 === 0)) progress.push(text);
        }
        if (orbitRun && text.startsWith("[DEBUG] orbit-checkpoint ") && !text.includes('"polls":0')) {
          const checkpoint = JSON.parse(text.slice("[DEBUG] orbit-checkpoint ".length));
          if (checkpoint.polls % 4096 === 0) console.log("[remodel-probe]", checkpoint.polls, checkpoint.status, checkpoint.actorStatus, checkpoint.nativeSteps.at(-1));
        }
        if (traceRuntime && text.startsWith("[TRACE] ")) {
          runtimeTrace.push(text.slice(0, 320));
          if (runtimeTrace.length > 128) runtimeTrace.shift();
        }
      });
      page.on("requestfailed", (request) => progress.push(new URL(request.url()).pathname + " " + request.failure()?.errorText));
      page.on("pageerror", (error) => progress.push(error.message));
      await page.goto(server.url.href, { timeout: 8_000 });
      let deadline: ReturnType<typeof setTimeout> | undefined;
      const timeout = new Promise<never>((_, reject) => { deadline = setTimeout(() => reject(Error("Chromium guest timed out")), orbitFinalize ? 1_440_000 : orbitRun ? 150_000 : (aviFallback || aviStreaming) ? 300_000 : jpeg ? 70_000 : 50_000); });
      try {
        const probe = page.evaluate(async ({ editorMode, closeVariant, traceClock, traceRuntime, bridgePath, vendorPath, aviWitness, aviBarrier, aviPair, aviTerminal }) => {
          if (traceRuntime) {
            const environment = await import(location.origin + vendorPath + "/environment.js");
            environment._setEnv({ SEMIO_RUNTIME_DIAGNOSTICS: "1" });
          }
          let frameData: string | undefined;
          let aviFile: File | undefined;
          if (editorMode === "editor" || editorMode === "editor-close" || editorMode === "negative") {
            const frame = await fetch("/frame.png");
            if (!frame.ok) throw Error("Editor PNG fixture unavailable");
            const bytes = new Uint8Array(await frame.arrayBuffer());
            frameData = "data:image/png;base64," + btoa(String.fromCharCode(...bytes));
          }
          if (editorMode === "jpeg") {
            const frame = await fetch("/frame.jpg");
            if (!frame.ok) throw Error("Editor JPEG fixture unavailable");
            const bytes = new Uint8Array(await frame.arrayBuffer());
            const digest = new Uint8Array(await crypto.subtle.digest("SHA-256", bytes));
            const hash = Array.from(digest, (byte) => byte.toString(16).padStart(2, "0")).join("");
            if (bytes.length !== 801 || hash !== "3cafb1f9cf4f1ac372f1740dfc1b018ce389e502fd8285bfe0481d1698471119") throw Error("Transferred JPEG fixture byte identity mismatch");
            frameData = "data:image/jpeg;base64," + btoa(String.fromCharCode(...bytes));
          }
          if (editorMode === "avi-fallback" || editorMode === "avi-stream") {
            const response = await fetch("/fixture.avi");
            if (!response.ok) throw Error("Editor AVI fixture unavailable");
            const bytes = new Uint8Array(await response.arrayBuffer());
            const digest = new Uint8Array(await crypto.subtle.digest("SHA-256", bytes));
            const hash = Array.from(digest, (byte) => byte.toString(16).padStart(2, "0")).join("");
            if (bytes.length !== 766_968 || hash !== "8c3d31a9b824b7039eec376af2497148029118cf627450b4d42c631bbae06869") throw Error("Transferred AVI fixture byte identity mismatch");
            aviFile = new File([bytes], "🎬️.avi", { type: "video/x-msvideo" });
            if (editorMode === "avi-fallback") frameData = await new Promise<string>((resolve, reject) => {
              const reader = new FileReader();
              reader.onerror = () => reject(reader.error ?? Error("AVI FileReader failed"));
              reader.onload = () => typeof reader.result === "string" ? resolve(reader.result) : reject(Error("AVI FileReader returned no data URL"));
              reader.readAsDataURL(new Blob([bytes], { type: "video/mp4" }));
            });
          }
          let aviWitnessPayload: string | undefined;
          if (aviWitness) {
            const response = await fetch("/witness.jpg");
            if (!response.ok) throw Error("Exact missing AVI JPEG fixture unavailable");
            const bytes = new Uint8Array(await response.arrayBuffer());
            const digest = new Uint8Array(await crypto.subtle.digest("SHA-256", bytes));
            const hash = Array.from(digest, (byte) => byte.toString(16).padStart(2, "0")).join("");
            if (bytes.length !== 10_646 || hash !== "d1e0dbd28ab412962f531ed6db7026130eca9921feb15c900884d0451c98b75d") throw Error("Missing AVI frame JPEG identity mismatch");
            aviWitnessPayload = "data:image/jpeg;base64," + btoa(String.fromCharCode(...bytes));
          }
          return (await import(location.origin + "/guest-probe.js")).run(frameData, editorMode, closeVariant, traceClock, bridgePath, aviFile, aviWitnessPayload, aviBarrier, aviPair, aviTerminal);
        }, { editorMode, closeVariant, traceClock, traceRuntime, bridgePath, vendorPath, aviWitness, aviBarrier, aviPair, aviTerminal });
        const result = await Promise.race([probe, timeout]);
        await writeFile(report, JSON.stringify({ chromium: browser.version(), elapsedMs: Math.round(performance.now() - started), progress, runtimeTrace, managedReceipt, ...result }, null, 2) + "\n");
        if (!result.ok) process.exitCode = 1;
      } finally {
        clearTimeout(deadline);
      }
    } finally {
      await browser.close();
    }
  } finally {
    await server.stop(true);
  }
} catch (error) {
  await writeFile(report, JSON.stringify({ ok: false, progress, runtimeTrace, message: error instanceof Error ? error.stack : String(error) }, null, 2) + "\n");
  throw error;
}
