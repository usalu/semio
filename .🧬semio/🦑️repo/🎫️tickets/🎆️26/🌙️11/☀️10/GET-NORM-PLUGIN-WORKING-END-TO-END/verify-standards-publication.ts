#!/usr/bin/env repo
import { guardedPlay, play, publishedModules, replayCapacity, runPlayPlan, waitForPublication, type PlayPlan } from "./guarded-play.ts";
import { holdNormSourceSnapshot, inspectNormSourceCohort } from "./verify-norm-source-cohort.ts";

const required = ["norm", "norm-eurocode", "norm-eurocode-structural", "norm-eurocode-materials", "norm-energy"];

/** 🎡️ Verifies all five signed bundles and exercises the Standards host's representative probes. */
export const standardsPlan: PlayPlan = {
  scope: "standards", port: "6033", lanes: ["din4108", "din18599", "en1990", "en1992", "en1995"],
  laneLog: (lane, phase) => `standards-${phase}-${lane}`, serverLog: "standards-live-server", readyAttempts: 90,
  environment: { PLAY_ROUTE_CONCURRENCY: "1" },
  probes: [
    { script: "verify-play-components.mjs", log: "standards-signed-delivery", args: ["delivery"] },
    { script: "probe-archive-play.mjs", log: "standards-din4108-archive", args: ["http://127.0.0.1:6033/#din4108", "300"], cwd: play },
    { script: "probe-eurocode-viewports.mjs", log: "standards-en1990-en1992-capacity", args: ["en1990", "en1992"] },
    { script: "verify-play-components.mjs", log: "standards-all-browser-workflows", args: ["browser"],
      environment: { PLAY_TEST_OBSERVE_ARCHIVES: "1", PLAY_TEST_PICKER_ROUNDTRIP: "1", PLAY_TEST_REQUIRE_DRAW: "1" } },
    { script: "probe-norm-catalogue-examples.mjs", log: "standards-catalogue-examples", cwd: play },
    { script: "verify-norm-source-cohort.ts", log: "standards-source-cohort" },
  ],
};

async function waitForStandards(_: string[], signal: AbortSignal) {
  const superseded = process.env.NORM_SUPERSEDED_WRAPPER_SHA;
  let ready: string[] = [];
  try {
    await waitForPublication(async () => {
      const receipts = (await publishedModules()).filter(receipt => receipt.pluginId !== "norm" || receipt.wasmSha256 !== superseded);
      const candidates = required.filter(id => receipts.some(receipt => receipt.pluginId === id));
      const next = (await inspectNormSourceCohort(candidates, receipts))
        .filter(result => result.verdict?.kind === "current").map(result => result.pluginId).sort();
      if (next.join() !== ready.join()) console.log(`[DEBUG] Published current Norm modules ${next.join(", ")}`);
      ready = next;
      return ready.length === required.length;
    }, 12000, "Missing signed Norm modules", signal);
  } catch (error) {
    signal.throwIfAborted();
    throw Error(`Missing signed Norm modules ${required.filter(id => !ready.includes(id)).sort().join(", ")}`, { cause: error });
  }
}

if (import.meta.main) await guardedPlay(import.meta.path, async (args, signal) => {
  const snapshot = args[1];
  await runPlayPlan(snapshot ? {
    ...standardsPlan, lanes: [], serverLog: "standards-replay-server",
    environment: { ...standardsPlan.environment, NORM_PLAY_REPLAY_SOURCE: snapshot },
    probes: standardsPlan.probes.map(probe => ({ ...probe, log: "replay-" + probe.log,
      ...(probe.script === "verify-norm-source-cohort.ts" ? { args: ["--snapshot-root", snapshot] } : {}) })),
  } : standardsPlan, signal, snapshot ? replayCapacity : undefined);
  console.log("[DEBUG] All Standards browser verification completed");
}, async (args, signal) => {
  if (!args.length) return waitForStandards(args, signal);
  if (args.length !== 2 || args[0] !== "--replay-snapshot" || !args[1]) throw Error("Usage: verify-standards-publication [--replay-snapshot <managed-checkout>]");
  await holdNormSourceSnapshot(args[1]);
  if ((await inspectNormSourceCohort(required, undefined, args[1])).some(row => row.verdict?.kind !== "current")) throw Error("The published Norm cohort does not attest the replay checkout");
}, args => args[0] === "--replay-snapshot" ? replayCapacity : undefined);
