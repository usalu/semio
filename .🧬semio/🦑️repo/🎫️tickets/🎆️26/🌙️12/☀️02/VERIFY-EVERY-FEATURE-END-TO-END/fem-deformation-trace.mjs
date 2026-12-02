import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { APPS } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/apps.mjs";
import { Ctx } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/lib.mjs";
import { writeGuestTrace } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/guest-trace.mjs";

const app = { ...APPS["3d"], url: process.argv[2] ?? APPS["3d"].url };
const suffix = process.argv[2] ? `preview-${new URL(app.url).port}` : "published";
const out = fileURLToPath(new URL("./🗑️generated/fem-deformation-" + suffix, import.meta.url));
const browser = await chromium.launch();
const ctx = new Ctx(app, browser, { out, shots: out });
try {
  await ctx.init();
  ctx.page.on("console", message => {
    if (message.text().includes("fem3d-rebind")) console.log(message.text());
  });
  await ctx.context.route(/bridge\.js(?:\?|$)/u, async route => {
    const response = await route.fetch();
    const body = await response.text();
    const marker = "const entry = { seq: seq++, side, interface: iface, function: name, args: args.map(guestTraceValue), outcome: { pending: !0 } };";
    assert.ok(body.includes(marker), "guest trace encoder");
    await route.fulfill({ response, body: body.replace(marker, 'if (side === "import" && name === "operationClockUs") return run.apply(target, args);\n' + marker) });
  });
  await ctx.boot(180000);
  await ctx.toSummary();
  await ctx.panel("Results", true);
  const control = name => ctx.page.getByRole("spinbutton", { name, exact: true }).first();
  const commit = async (input, value) => {
    await input.fill(String(value));
    await input.press("Enter");
  };
  const before = await ctx.caption();
  const scale = control("Deformation Scale");
  const originalScale = Number(await scale.inputValue());
  const targetScale = originalScale === 500 ? 600 : 500;
  assert.ok(Number.isFinite(originalScale), "authored deformation control");
  const pixels = await ctx.hash(app.resultsClip);
  const started = Date.now();
  await commit(scale, targetScale);
  const changedAt = await ctx.changed(pixels, null, 15000, app.resultsClip);
  const settledAt = await ctx.solved(30000);
  const after = await ctx.caption();
  console.log(JSON.stringify({ kind: "deformationScale", before, originalScale, targetScale, readback: Number(await scale.inputValue()), after, changedAt, settledAt, elapsed: Date.now() - started }));
  await ctx.shot("scale-after");
  const modalCount = control("Modal Count");
  const initialCount = Number(await modalCount.inputValue());
  await commit(modalCount, initialCount + 1);
  const controlCommittedAt = await ctx.until(async () => Number(/Modal Count\s+(\d+)/iu.exec(await ctx.text())?.[1]) === initialCount + 1, 20000, 200);
  assert.ok(controlCommittedAt >= 0, "the native document has the edited modal count");
  await ctx.until(async () => app.pending.test(await ctx.caption()), 5000, 100);
  const controlSettledAt = await ctx.solved(110000);
  console.log(JSON.stringify({ kind: "modalCount", initialCount, readback: Number(await modalCount.inputValue()), caption: await ctx.caption(), controlCommittedAt, controlSettledAt }));
  if (process.env.FEM_GUEST_TRACE === "1") {
    const tracePath = out + "/guest-trace.json";
    await writeGuestTrace(ctx.page, tracePath);
    const trace = JSON.parse(await readFile(tracePath, "utf8"));
    const command = (call, field) => {
      if (call.function !== "stageCommandPage" || !call.args[1]?.$bytes) return false;
      const payload = Buffer.from(call.args[1].$bytes, "base64").toString("utf8");
      return payload.includes("setAnalysisSettings") && payload.includes(field);
    };
    const guest = trace.calls.find(actor => actor.calls.some(call => command(call, "deformationScale")));
    assert.ok(guest && !guest.truncated, "an untruncated guest recorded the display edit");
    const scaleSequence = guest.calls.find(call => command(call, "deformationScale")).seq;
    const modalSequence = guest.calls.find(call => call.seq > scaleSequence && command(call, "modalCount"))?.seq;
    assert.ok(modalSequence, "the trace separates scale from its numerical control");
    const solveJobs = guest.calls.flatMap(call => (call.outcome?.ok?.effects ?? []).filter(effect =>
      effect.tag === "spawn-job" && effect.val?.kind === "semio.fem3d.mounted-live-visual",
    ).map(effect => ({ seq: call.seq, id: effect.val.job.$int })));
    const scaleJobs = solveJobs.filter(job => job.seq > scaleSequence && job.seq < modalSequence);
    const controlJobs = solveJobs.filter(job => job.seq > modalSequence);
    console.log(JSON.stringify({ scaleSequence, modalSequence, displaySolveJobs: scaleJobs, controlSolveJobs: controlJobs }));
    assert.equal(scaleJobs.length, 0, "the display edit reuses the mounted solve");
    assert.ok(controlJobs.length > 0, "the modal-count edit starts a new solve");
  }
  assert.ok(changedAt >= 0, "deformation scale changes visible results");
  assert.ok(controlSettledAt >= 0, "physics edit settles after deformation scale");
  assert.ok(settledAt >= 0, "display-only edit leaves the current result settled");
} finally {
  await browser.close();
}
