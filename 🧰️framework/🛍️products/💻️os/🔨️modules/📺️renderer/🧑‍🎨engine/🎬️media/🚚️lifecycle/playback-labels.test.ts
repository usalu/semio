import { expect, test } from "bun:test";
import labels from "./playback-labels.json";
import { mediaPlaybackLabelsV1 } from "./🟦️.ts";

test("playback labels follow the explicit locale", () => {
  for (const locale of ["en", "de"] as const) expect(mediaPlaybackLabelsV1(locale)).toEqual(labels[locale]);
});
