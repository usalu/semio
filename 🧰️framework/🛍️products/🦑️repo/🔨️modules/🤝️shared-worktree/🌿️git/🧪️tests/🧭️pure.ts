import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { assembleViewV1, branchRefV1, gitCandidatesV1, gitPinsHashV1, gitStageRetryDelayV1, indexRealmV1, checkoutPathV1, parseGitViewV1 } from "../🟦️.ts";

const load = (name: string) => JSON.parse(readFileSync(new URL(`./🧫️fixtures/${name}`, import.meta.url), "utf8"));

describe("🧭️ pure git fixtures shared with the Rust twin", () => {
  const pure = load("🧭️pure.json");
  test("realm, branches, retries, candidates and the pins hash", () => {
    for (const row of pure.realm) expect(indexRealmV1(row.path)).toBe(row.expect);
    for (const row of pure.checkout) expect(checkoutPathV1(row.path)).toBe(row.expect);
    for (const row of pure.checkout) expect(!/^\.git\//u.test(row.path) && !/^\.cache\/f\/index(?:-base$|\/)/u.test(row.path)).toBe(row.expect);
    for (const row of pure.branches) expect(branchRefV1(row.path)).toBe(row.expect);
    for (const row of pure.retries) expect(gitStageRetryDelayV1(row.attempts)).toBe(row.expect);
    for (const row of pure.candidates) expect([...gitCandidatesV1(row.environment, row.platform)]).toEqual(row.expect);
    expect(gitPinsHashV1()).toBe(pure.pinsHash);
  });
  test("the view parser", () => {
    for (const row of load("🪟️view.json").cases) {
      const view = parseGitViewV1(row.porcelain, row.extra);
      expect({ staged: view.staged, modified: view.modified, deleted: view.deleted, untracked: view.untracked, digest: view.digest, lines: [...view.lines], stage: [...view.stage] }).toEqual(row.expect);
    }
    expect(assembleViewV1([], []).lines).toEqual([]);
  });
});
