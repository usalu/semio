#!/usr/bin/env repo
import { join } from "node:path";
import { guardedPlay, publishedModules, replayCapacity, root, runPlayPlan } from "./guarded-play.ts";
import { standardsPlan } from "./verify-standards-publication.ts";
import { normReplayProfile } from "./stage-norm-play-replay.ts";
import { holdNormSourceSnapshot, inspectNormSourceCohort } from "./verify-norm-source-cohort.ts";
import { selectNormReplayCohortV1 } from "./norm-replay-cohort.ts";

const cohort = process.env.NORM_PLAY_REPLAY_COHORT;

function selectedReplay(snapshot: string | undefined, phase: string | undefined, ids: readonly string[]) {
  if (!snapshot || (phase !== "browser" && phase !== "workflow" && phase !== "joint")) {
    throw Error("A managed checkout and browser, workflow or joint phase are required");
  }
  if (phase === "joint" && (cohort !== "structural" || ids.length !== 1 || ids[0] !== "en1992")) {
    throw Error("The focused joint check requires the Structural EN 1992 route");
  }
  return { snapshot, phase, required: selectNormReplayCohortV1(cohort, ids) };
}

await guardedPlay(import.meta.path, async ([source, mode, ...ids], signal) => {
  const { snapshot, phase } = selectedReplay(source, mode, ids);
  const jointOnly = phase === "joint";
  const runJoint = jointOnly || (process.env.NORM_PLAY_REPLAY_JOINT === "1" && ids.includes("en1992"));
  const log = process.env.NORM_PLAY_REPLAY_LOG
    ?? (normReplayProfile() === "release" ? "norm-release-replay" : "norm-workflow-replay");
  if (!/^[a-z0-9-]{1,72}$/u.test(log)) throw Error("A finite replay log name is required");
  await runPlayPlan({
    ...standardsPlan, port: "6037", lanes: [], serverLog: `${log}-server`,
    environment: { ...standardsPlan.environment, NORM_PLAY_REPLAY_SOURCE: snapshot,
      PLAY_TEST_OBSERVE_ARCHIVES: "1", PLAY_TEST_PICKER_ROUNDTRIP: "1", PLAY_TEST_REQUIRE_DRAW: "1" },
    probes: [
      ...(!jointOnly ? [{ script: "verify-play-components.mjs", log: cohort === "full" ? `${log}-delivery` : log, args: [phase, ...ids],
        environment: { PLAY_COMPONENT_RUN_NAME: process.env.NORM_PLAY_REPLAY_LOG } }] : []),
      ...(runJoint ? [{ script: "verify-en1992-joint-browser.mjs", log: `${log}-joint-remedy`, args: [] }] : []),
    ],
  }, signal, replayCapacity);
}, async ([source, mode, ...ids]) => {
  const { snapshot, required } = selectedReplay(source, mode, ids);
  await holdNormSourceSnapshot(snapshot);
  const active = await publishedModules(join(root, ".cache/b/p/m/browser", normReplayProfile()));
  if ((await inspectNormSourceCohort(required, active, snapshot)).some(row => row.verdict?.kind !== "current")) {
    throw Error("The published Norm cohort does not attest the replay checkout");
  }
}, () => replayCapacity);
