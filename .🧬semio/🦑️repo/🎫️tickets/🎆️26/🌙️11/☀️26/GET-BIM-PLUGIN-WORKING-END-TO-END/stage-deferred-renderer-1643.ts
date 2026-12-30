import reviewed from "./bim-deferred-renderer.json" with { type: "json" };
import { existsSync, mkdtempSync, readFileSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { landBaseProblemsV1, landChangesetV1, landStageWriteV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
import { withExistingCheckoutSnapshotV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { landLiveBytesV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/📖️live-read/🟦️.ts";

const ticket = fileURLToPath(new URL(".", import.meta.url));
const liveRoot = fileURLToPath(new URL("../../../../../../../", import.meta.url));
const generated = join(ticket, "🗑️generated");
const sha = (bytes: Uint8Array) => Bun.SHA256.hash(bytes, "hex");

function stageRenderer(root: string, useOverlay: boolean, publish: boolean, id: string, mode: string) {
  const staged = useOverlay ? landChangesetV1(join(generated, reviewed.sourcePart)) : undefined;
  for (const { path, sha256: expected, staged: fromOverlay } of reviewed.dependencies) {
    const bytes = staged && fromOverlay ? staged.bytes.get(path) : landLiveBytesV1(join(root, path));
    if (!bytes || sha(bytes) !== expected) throw new Error("Required renderer dependency changed: " + path);
  }

  const decoder = new TextDecoder("utf-8", { fatal: true });
  const encoder = new TextEncoder();
  const proposals = reviewed.reviews.map((review) => {
    const { path, report, reportHash, before, after } = review;
    const reportBytes = readFileSync(join(ticket, report));
    if (sha(reportBytes) !== reportHash) throw new Error("Renderer review changed: " + report);
    const bytes = landLiveBytesV1(join(root, path));
    const liveHash = sha(bytes);
    if (liveHash !== before) throw new Error("Renderer base changed: " + path + " " + liveHash);
    const diff = /^\x60\x60\x60diff\n([\s\S]*?)^\x60\x60\x60$/m.exec(decoder.decode(reportBytes));
    if (!diff) throw new Error("Missing renderer diff: " + report);
    const [from, to, ...lines] = diff[1]!.match(/[^\n]*\n/g) ?? [];
    if (from !== "--- current-live/" + path + "\n" || to !== "+++ proposed/" + path + "\n") {
      throw new Error("Renderer patch path changed: " + report);
    }
    let source = decoder.decode(bytes);
    for (let cursor = 0; cursor < lines.length;) {
      if (!lines[cursor++]!.startsWith("@@ ")) throw new Error("Invalid renderer hunk: " + report);
      let prior = "", next = "";
      while (cursor < lines.length && !lines[cursor]!.startsWith("@@ ")) {
        const row = lines[cursor++]!;
        const marker = row[0];
        if (marker !== " " && marker !== "-" && marker !== "+") throw new Error("Invalid renderer patch row: " + report);
        if (marker !== "+") prior += row.slice(1);
        if (marker !== "-") next += row.slice(1);
      }
      const at = source.indexOf(prior);
      if (!prior || at < 0 || at !== source.lastIndexOf(prior)) throw new Error("Renderer patch context is not unique: " + report);
      source = source.slice(0, at) + next + source.slice(at + prior.length);
    }
    const proposed = encoder.encode(source);
    if (sha(proposed) !== after) throw new Error("Renderer proposed digest changed: " + path);
    return { path, before, after, proposed };
  });

  const directory = join(generated, id);
  if (publish && existsSync(directory)) throw new Error("A renderer follow-up stage already exists");
  const scratch = mkdtempSync(join(generated, id + "-"));
  try {
    writeFileSync(join(scratch, "stage.json"), JSON.stringify({
      version: 1, id, lane: "agent", title: "Complete BIM renderer refusal handling", bases: {}, objects: {}, deletes: [],
    }), { flag: "wx" });
    for (const { path, proposed } of proposals) landStageWriteV1(root, scratch, path, proposed, root);
    const stage = landChangesetV1(scratch);
    if (stage.entries.length !== proposals.length || stage.entries.some((entry) => !proposals.some((proposal) =>
      entry.path === proposal.path && entry.base === proposal.before && entry.after === proposal.after))
      || landBaseProblemsV1(root, stage).length) {
      throw new Error("Managed renderer stage no longer matches the exact review");
    }
    if (publish) {
      if (existsSync(directory)) throw new Error("A renderer follow-up stage already exists");
      renameSync(scratch, directory);
    }
  } finally {
    rmSync(scratch, { recursive: true, force: true });
  }

  console.log(JSON.stringify({ mode, ...(publish ? { directory } : {}), objects: proposals.map(({ path, before, after }) => ({ path, before, after })) }));
}

const [mode, receiptFile, receiptPin, ...rest] = process.argv.slice(2);
const digest = /^[a-f0-9]{64}$/u;
if ((mode === "--check-overlay" || mode === "--stage") && receiptFile === undefined) {
  stageRenderer(liveRoot, mode === "--check-overlay", mode === "--stage", "rf", mode);
} else if ((mode === "--check-frozen" || mode === "--stage-frozen") && receiptFile && receiptPin && digest.test(receiptPin) && !rest.length) {
  const receipt = readFileSync(receiptFile);
  if (sha(receipt) !== receiptPin) throw new Error("Frozen renderer source receipt differs from its pin");
  const anchor = JSON.parse(receipt.toString("utf8"));
  if (anchor?.schema !== "semio.bim.frozen-lock-input/v1" || !digest.test(anchor.sourceCut ?? "") ||
      !digest.test(anchor.planPin ?? "") || anchor.stage !== reviewed.sourcePart.split("/")[0]) {
    throw new Error("Frozen renderer source receipt does not identify the reviewed release");
  }
  const bytes = readFileSync(join(generated, "overlay-batch-plan.json"));
  if (sha(bytes) !== anchor.planPin) throw new Error("Frozen renderer plan differs from its pin");
  const patches = JSON.parse(bytes.toString("utf8")).deferredWrites;
  if (!patches || Object.keys(patches).length !== reviewed.reviews.length ||
      reviewed.reviews.some(({ path, before, after }) => patches[path]?.before !== before || patches[path]?.after !== after)) {
    throw new Error("Deferred renderer review differs from the frozen source plan");
  }
  const controller = new AbortController();
  const cancel = () => controller.abort(new Error("Frozen renderer verification cancelled"));
  process.once("SIGINT", cancel);
  process.once("SIGTERM", cancel);
  try {
    await withExistingCheckoutSnapshotV1(liveRoot, anchor.snapshot, controller.signal, async snapshot => {
      if (snapshot.digest !== anchor.sourceCut) throw new Error("Frozen renderer source generation differs from its pin");
      stageRenderer(snapshot.root, true, mode === "--stage-frozen", "rff", mode);
    });
  } finally {
    process.off("SIGINT", cancel);
    process.off("SIGTERM", cancel);
  }
} else {
  throw new Error("Use --check-overlay, --stage, --check-frozen RECEIPT SHA256, or --stage-frozen RECEIPT SHA256");
}
