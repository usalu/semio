import { expect, test } from "bun:test";
import { pruneWindowFocusV1, recentWindowIdsV1, recordWindowFocusV1, selectRecentWindowIdV1 } from "./🟦️.ts";

test("focus history keeps the newest live window and removes retired owners", () => {
  const first = recordWindowFocusV1([], "a");
  const recent = recordWindowFocusV1(recordWindowFocusV1(first, "b"), "a");
  expect(recent).toEqual(["a", "b"]);
  expect(recordWindowFocusV1(recent, "a")).toBe(recent);
  expect(pruneWindowFocusV1(recent, id => id === "a")).toEqual(["b"]);
  expect(pruneWindowFocusV1(recent, () => false)).toBe(recent);
  const roster = [{ id: "a", windowKindId: "view" }, { id: "b", windowKindId: "view" }];
  expect(recentWindowIdsV1(["gone", "b", "b", "a"], roster)).toEqual(["b", "a"]);
  expect(selectRecentWindowIdV1(recent, roster, "view")).toBe("a");
  expect(selectRecentWindowIdV1([], roster, "view")).toBeNull();
});
