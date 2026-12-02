#!/usr/bin/env repo
import { join } from "node:path";
import { guardedPlay, publishedModules, replayCapacity, root, runPlayPlan } from "./guarded-play.ts";
import { standardsPlan } from "./verify-standards-publication.ts";
import { normReplayProfile } from "./stage-norm-play-replay.ts";
import { holdNormSourceSnapshot, inspectNormSourceCohort } from "./verify-norm-source-cohort.ts";

const required = ["norm", "norm-energy", "norm-eurocode", "norm-eurocode-materials", "norm-eurocode-structural"];

await guardedPlay(import.meta.path, async ([snapshot, phase, ...ids], signal) => {
  const log = process.env.NORM_PLAY_REPLAY_LOG
    ?? (normReplayProfile() === "release" ? "norm-release-replay" : "norm-workflow-replay");
  if (!/^[a-z0-9-]{1,72}$/u.test(log)) throw Error("A finite replay log name is required");
  await runPlayPlan({
    ...standardsPlan, port: "6037", lanes: [], serverLog: `${log}-server`,
    environment: { ...standardsPlan.environment, NORM_PLAY_REPLAY_SOURCE: snapshot,
      PLAY_TEST_OBSERVE_ARCHIVES: "1", PLAY_TEST_PICKER_ROUNDTRIP: "1", PLAY_TEST_REQUIRE_DRAW: "1" },
    probes: [
      { script: "verify-play-components.mjs", log, args: [phase!, ...ids],
        environment: { PLAY_COMPONENT_RUN_NAME: process.env.NORM_PLAY_REPLAY_LOG } },
      ...(process.env.NORM_PLAY_REPLAY_JOINT === "1" && ids.includes("en1992")
        ? [{ script: "verify-en1992-joint-browser.mjs", log: `${log}-joint-remedy`, args: [] }]
        : []),
    ],
  }, signal, replayCapacity);
}, async ([snapshot, phase, ...ids]) => {
  if (!snapshot || (phase !== "browser" && phase !== "workflow") || !ids.length || new Set(ids).size !== ids.length) {
    throw Error("A managed checkout, browser or workflow phase, and distinct Standards IDs are required");
  }
  await holdNormSourceSnapshot(snapshot);
  const active = await publishedModules(join(root, ".cache/b/p/m/browser", normReplayProfile()));
  if ((await inspectNormSourceCohort(required, active, snapshot)).some(row => row.verdict?.kind !== "current")) {
    throw Error("The published Norm cohort does not attest the replay checkout");
  }
}, () => replayCapacity);
