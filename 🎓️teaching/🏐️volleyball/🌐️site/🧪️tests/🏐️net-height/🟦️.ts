/** 🏐️ Shared and restored net selection reaches the match and ball crossing.
 * @see ./🥒️.feature */
import { expect, it } from "vitest";
import { Plane, Ray, Vector3 } from "three";
import { BALLS, createBall, simulate } from "../../../🔨️modules/🏐️ball/🟦️.ts";
import { vec } from "../../../🔨️modules/📐️units/🟦️.ts";
import { courtOf } from "../../../🔨️modules/🎬️rally/🗺️plan/🟦️.ts";
import { startLog } from "../../🎯️targets/⚛️react/🔨️modules/🔌️library/🎬️match/🟦️.ts";
import { INITIAL_SETUP, SiteStore, memoryStorage } from "../../🎯️targets/⚛️react/🔨️modules/💾️persistence/🟦️.ts";
import { parseSimulatorQuery, simulatorHash } from "../../🎯️targets/⚛️react/🔨️modules/🗺️routing/🟦️.ts";

it.each([["men", 2.43, "net"], ["women", 2.24, "over"]] as const)("carries %s net through sharing and storage to physics", (net, height, result) => {
  const setup = { ...INITIAL_SETUP, net };
  const hash = simulatorHash({ setup, commands: [] });
  const shared = parseSimulatorQuery(new URLSearchParams(hash.split("?")[1])).setup!;
  const storage = memoryStorage();
  const store = new SiteStore(storage, true);
  store.dispatch({ type: "session-started", session: { setup: shared, commands: [] } });
  const restored = new SiteStore(storage, true).getSnapshot().session!.setup;
  const state = startLog(restored).states[0]!;
  expect(state.netHeight).toBe(net);
  expect(state.netHeightM).toBe(height);
  const t = 0.5;
  const run = simulate(createBall(vec(-5, 2.45 + 0.5 * 9.80665 * t * t, 0), vec(10, 0, 0)), { ball: BALLS["fivb-indoor"]!, airDensity: 0 }, { duration: 1, net: courtOf("indoor", state.netHeightM).net });
  const crossing = run.events.find((event) => event.kind === "net");
  const oracle = new Ray(new Vector3(-5, 2.45, 0), new Vector3(1, 0, 0)).intersectPlane(new Plane(new Vector3(1, 0, 0), 0), new Vector3())!;
  expect(crossing).toMatchObject({ result });
  if (crossing?.kind !== "net") throw new Error("missing crossing");
  expect(crossing.clearanceM).toBeCloseTo(oracle.y - BALLS["fivb-indoor"]!.radiusM - height, 5);
});
