/** 📷️ A board that keeps its own view is no camera: the opening is not judged by an answer it never gives, so the page neither reloads nor calls the drawing stalled. */
import { describe, expect, it } from "vitest";
import { answersForCameraV1 } from "../../🟦️.ts";
import { createOpeningSignalsV1, START_WATCH_V1, watchStartV1 } from "../../../../📚️DocumentLibrary/🧭️session/🟦️.ts";
import law from "./🔣️.json" with { type: "json" };

describe("a canvas asked for its camera", () => {
  for (const row of law.cases) {
    it(row.name, async () => {
      const layers = JSON.stringify(row.layers);
      expect(answersForCameraV1(row.cameraSync, layers)).toBe(row.answers);
      const signs = createOpeningSignalsV1(), done: string[] = [];
      if (answersForCameraV1(row.cameraSync, layers)) signs.onCameraAskedV1(() => {});
      const opening = signs.renewSignsV1(), passed = Promise.resolve();
      const outcome = await watchStartV1({
        bound: passed, delivered: passed, answered: new Promise(() => {}), shown: passed, refused: new Promise(() => {}), confirmed: async () => true,
        wait: (milliseconds) => (milliseconds === START_WATCH_V1.bound || milliseconds === START_WATCH_V1.picture ? new Promise((resolve) => setTimeout(resolve, 20)) : Promise.resolve()),
        now: () => 0, camera: () => signs.cameraThereV1(opening), changed: () => false, superseded: () => false, stored: async () => true, reloadedAt: () => null,
        reload: () => done.push("reload"), stuck: () => done.push("stalled"), log: () => {},
      });
      expect([outcome, done]).toEqual(row.answers ? ["reloaded", ["reload"]] : ["alive", []]);
    });
  }
});
