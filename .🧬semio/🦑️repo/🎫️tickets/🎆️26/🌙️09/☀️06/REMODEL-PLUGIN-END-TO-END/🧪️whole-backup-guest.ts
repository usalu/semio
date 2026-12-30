/** 🧪️ Checked, ticket-only whole-command variant of the existing exact-source guest probe. */
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { readFile, mkdir, stat, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

const ticket = import.meta.dir;
const driver = join(ticket, "folder-guest-bun.ts");
const web = join(ticket, "folder-guest-web.ts");
const optimized = process.argv.includes("--optimized");
const paged = process.argv.includes("--paged");
if (paged && !optimized) throw Error("paged comparison requires the checked optimized materialization");
const output = join(ticket, "🗑️generated", paged ? "paged-backup-optimized" : optimized ? "whole-backup-optimized" : "whole-backup-guest");
const component = "764296b737c0adad65e869b92a4f19112d91cc5ead80d706b1eb59b13191dfae";
const core = "b13ba141a3bd9c4e99fe007c481744f7aed8003d38ad7c15cd4ff01f7c0d95b5";
const archive = join(ticket, "🗑️generated/release-1226/fresh-reconstruction-8fee71-ack-1139/remodeling-20261227T115143Z.semio-archive");
const before = await stat(archive), hash = createHash("sha256");
let size = 0;
for await (const part of createReadStream(archive)) { size += part.length; hash.update(part); }
const after = await stat(archive);
if (!before.isFile() || before.ino !== after.ino || before.mtimeMs !== after.mtimeMs || size !== 8154128 || after.size !== size || hash.digest("hex") !== "2385f0cd2c61548262012fd8823ee26137164fd9af0fc9603a72af3ab5c13f9e") throw Error("captured backup identity changed");
const release = "/Volumes/SemioBuild/state/b/p/m/browser/release/modules/📸️remodel";
const optimizedHashes: Record<string, string> = {
  "semio_hub_remodel_component.core.wasm": "d31ee5767553d4cd900ae257cf53bb448622d26b1c88b30a0d88e7cf834a5919",
  "semio_hub_remodel_component.core2.wasm": "9aaa1de24fe45e091745da8a4d387ac2ac3a32d9ac4f424b488c3cacfee8e813",
  "semio_hub_remodel_component.core3.wasm": "6e2749a17f0b6133404a3a0bf9a390218a47333419a23dd8bff761a084761bba",
};
if (optimized) {
  const generated = join(ticket, "🗑️generated/unoptimized-folder-diagnostic/release-8fee71-prepare");
  const original = JSON.parse(await readFile(join(generated, "unoptimized-provenance.json"), "utf8"));
  const receiptBytes = await readFile(join(release, "🧾️receipt.json"));
  const receipt = JSON.parse(receiptBytes.toString("utf8"));
  const transpile = JSON.parse(await readFile(join(release, "🧾️transpile.json"), "utf8"));
  if (createHash("sha256").update(receiptBytes).digest("hex") !== original.receiptSha256 || receipt.wasmSha256 !== component || receipt.sourceTreeDigest !== original.sourceTreeDigest || transpile.componentReceiptSha256 !== original.receiptSha256 || transpile.rawComponentSha256 !== component || transpile.transpile?.digest !== original.stageKey) throw Error("optimized receipt or source binding differs");
  const rows = transpile.optimized;
  if (!Array.isArray(rows) || rows.length !== 3) throw Error("optimized core inventory differs");
  for (const [name, expected] of Object.entries(optimizedHashes)) {
    const row = rows.find((value: any) => value.core === name);
    const raw = original.stageFiles.find((value: any) => value.path === name);
    if (!row || !raw || row.observation?.key?.inputs?.core !== raw.sha256 || row.observation?.files?.length !== 1 || row.observation.files[0].sha256 !== expected) throw Error("optimized output receipt differs: " + name);
    const bytes = await readFile(join(release, name));
    if (bytes.length !== row.observation.files[0].bytes || createHash("sha256").update(bytes).digest("hex") !== expected) throw Error("optimized output bytes differ: " + name);
  }
  for (const [name, expected] of [["🌉️bridge.js", original.bridge], ["semio_hub_remodel_component.js", original.rewrittenModule]] as const) {
    const bytes = await readFile(join(release, name));
    if (bytes.length !== expected.bytes || createHash("sha256").update(bytes).digest("hex") !== expected.sha256) throw Error("optimized runtime glue differs: " + name);
  }
  console.log(JSON.stringify({ diagnostic: "optimized-materialized-core-comparison", component, sourceTreeDigest: receipt.sourceTreeDigest, stage: original.stageKey, cores: optimizedHashes }));
}
for (const [name, value] of Object.entries({ SEMIO_DIAGNOSTIC_PREPARED_RUN: "release-8fee71-prepare", SEMIO_DIAGNOSTIC_EXPECT_COMPONENT_SHA256: component, SEMIO_DIAGNOSTIC_EXPECT_CORE_SHA256: core, SEMIO_DIAGNOSTIC_CAPTURE_ID: "fresh-reconstruction-8fee71" })) {
  if (process.env[name] !== undefined && process.env[name] !== value) throw Error(`conflicting ${name}`);
  process.env[name] = value;
}
const once = (text: string, before: string, after: string) => {
  if (text.indexOf(before) < 0 || text.indexOf(before) !== text.lastIndexOf(before)) throw Error(`probe anchor changed: ${before.slice(0, 100)}`);
  return text.replace(before, after);
};
let probe = await readFile(web, "utf8");
if (!paged) {
probe = once(probe, "decodeFolderArchiveLoadReplyV1, encodeDocumentArchiveBytes,", "decodeFolderArchiveLoadReplyV1, decodeDocumentArchiveBytes, encodeDocumentArchiveBytes,");
const miniStart = probe.indexOf("  const source = new Uint8Array([1, 1, 65, 1, 66, 0]);");
const miniEnd = probe.indexOf("  let seq = 10;", miniStart);
if (miniStart < 0 || miniEnd < 0) throw Error("mounted warmup anchors changed");
probe = probe.slice(0, miniStart) + probe.slice(miniEnd);
const restoreStart = probe.indexOf("  const restore = async (archive: Uint8Array, sequence: bigint, document: string) => {");
const restoreEnd = probe.indexOf("  const frontierResponse = await fetch(\"/frontier-archive\");", restoreStart);
if (restoreStart < 0 || restoreEnd < 0) throw Error("restore anchors changed");
probe = probe.slice(0, restoreStart) + `
  const restore = async (archive: Uint8Array, sequence: bigint, document: string) => {
    drainStopped = false;
    let failed = false;
    try {
      const started = performance.now();
      const decoded = decodeDocumentArchiveBytes(archive);
      const admitSeq = seq;
      const operation = BigInt(admitSeq);
      record("whole-admission", { step: "start", sequence: admitSeq, bytes: archive.length, members: decoded.members.length, expectedDocument: document });
      const admission = await command({ LoadDocumentArchive: { seq: admitSeq, archive: decoded } });
      if (!admission.some(frame => "Done" in frame && frame.Done.in_reply_to === admitSeq)) throw Error("whole archive admission missing Done");
      record("whole-admission", { step: "done", sequence: admitSeq, operation });
      armContinuousDrain();
      let outcome = "", terminalFault: unknown;
      for (let attempt = 0; attempt < 32768; attempt++) {
        checkDrain();
        if (drainMode === "interleaved") await pumpOperation();
        const pollSeq = seq, frames = await command({ PollDocumentArchiveLoad: { seq, operation } }, attempt);
        checkDrain(); armContinuousDrain();
        const frame = documentArchiveLoadReplyV1(frames, pollSeq);
        if (!frame || !("DocumentArchiveLoad" in frame)) throw Error("whole archive status missing");
        const status = frame.DocumentArchiveLoad.status;
        if (status.operation !== operation) throw Error("whole archive operation changed");
        outcome = status.state;
        if (sample(attempt) || outcome === "ready" || outcome === "fault" || outcome === "cancelled") record("poll", { step: "operation-status", attempt, operation, outcome, completed: status.completed, total: status.total, lastTurn });
        if (outcome === "fault") { try { terminalFault = decodePackValue(Uint8Array.from(status.fault)); } catch { terminalFault = new TextDecoder().decode(Uint8Array.from(status.fault)); } }
        if (outcome === "ready" || outcome === "fault" || outcome === "cancelled") break;
        if (outcome !== "pending" && outcome !== "running") throw Error("unknown load status " + outcome);
        await nextArchivePollTurnV1();
      }
      if (outcome !== "ready" && outcome !== "fault" && outcome !== "cancelled") throw Error("whole archive did not reach a terminal state");
      const ackSeq = seq, ack = await command({ AcknowledgeDocumentArchiveLoad: { seq, operation } });
      if (!ack.some(frame => "Done" in frame && frame.Done.in_reply_to === ackSeq)) throw Error("whole archive terminal ACK missing");
      record("ack", { step: "terminal-acknowledged", outcome, operation });
      if (outcome !== "ready") throw Error("whole archive terminal " + outcome + ": " + JSON.stringify(terminalFault, (_key, value) => typeof value === "bigint" ? value.toString() : value));
      const identitySeq = seq, identities = await command({ ReadDocumentIdentity: { seq: BigInt(seq) } });
      const identity = identities.find(frame => "DocumentIdentity" in frame && frame.DocumentIdentity.in_reply_to === BigInt(identitySeq));
      if (!identity || !("DocumentIdentity" in identity) || identity.DocumentIdentity.identity.app_instance_id !== instance || identity.DocumentIdentity.identity.parent_document_id !== document) throw Error("whole archive document identity differs");
      record("identity", { step: "verified", document, instance });
      const readSeq = seq, read = await command({ ReadDocumentArchive: { seq } });
      const found = read.find(frame => "DocumentArchive" in frame && frame.DocumentArchive.in_reply_to === readSeq);
      if (!found || !("DocumentArchive" in found)) throw Error("whole archive readback missing");
      const readback = encodeDocumentArchiveBytes(found.DocumentArchive.archive);
      if (readback.length !== archive.length || !readback.every((byte, index) => byte === archive[index])) throw Error("whole archive readback changed");
      record("read", { step: "verified", bytes: readback.length });
      return { ok: true as const, size: archive.length, operation: operation.toString(), outcome, readbackBytes: readback.length, readyMs: performance.now() - started, expectedDocument: document };
    } catch (error) { failed = true; throw error; } finally { drainStopped = true; await drainTask; if (!failed) checkDrain(); }
  };
` + probe.slice(restoreEnd);
}
if (paged) console.log(JSON.stringify({ diagnostic: "optimized-paged-bun-comparison", source: "folder-guest-web" }));
let source = await readFile(driver, "utf8");
source = once(source, "const ticket = import.meta.dir;", `const ticket = ${JSON.stringify(ticket)};`);
source = once(source, 'const output = join(generated, "bun-probe.mjs");', `const output = ${JSON.stringify(join(output, "whole-probe.mjs"))};`);
source = once(source, '  builder.onLoad({ filter: /.*/u }, ({ path }) => {', `  builder.onLoad({ filter: /folder-guest-web\\.ts$/u }, ({ path }) => { if (path !== probe) throw Error("unexpected probe module"); loaded.add(path); return { contents: ${JSON.stringify(probe)}, loader: "ts" }; });\n  builder.onLoad({ filter: /.*/u }, ({ path }) => {`);
if (optimized) {
  source = once(source, 'if (path === join(moduleDir, leaf) && cores.has(leaf)) return new Response(Bun.file(join(stage, leaf)), { headers: { "content-type": "application/wasm" } });', `if (path === join(moduleDir, leaf) && cores.has(leaf)) { const data = await readFile(join(${JSON.stringify(release)}, leaf)); const expected = ${JSON.stringify(optimizedHashes)}[leaf]; if (!expected || createHash("sha256").update(data).digest("hex") !== expected) throw Error("optimized core fetch changed: " + leaf); return new Response(data, { headers: { "content-type": "application/wasm" } }); }`);
  source = once(source, 'cores.get(coreName)?.sha256', `${JSON.stringify(optimizedHashes)}[coreName]`);
  source = once(source, 'diagnostic: "bun-unoptimized-guest"', 'diagnostic: "bun-optimized-materialized-core-comparison"');
}
await mkdir(output, { recursive: true });
const bundle = await Bun.build({ entrypoints: [driver], target: "bun", format: "esm", plugins: [{ name: "whole-driver", setup(builder) {
  builder.onLoad({ filter: /folder-guest-bun\.ts$/u }, ({ path }) => { if (path !== driver) throw Error("unexpected driver"); return { contents: source, loader: "ts" }; });
} }] });
if (!bundle.success || bundle.outputs.length !== 1) throw Error("whole driver bundle failed: " + bundle.logs.join("; "));
const generatedDriver = join(output, "whole-driver.mjs");
await writeFile(generatedDriver, await bundle.outputs[0].text());
await import(pathToFileURL(generatedDriver).href);
