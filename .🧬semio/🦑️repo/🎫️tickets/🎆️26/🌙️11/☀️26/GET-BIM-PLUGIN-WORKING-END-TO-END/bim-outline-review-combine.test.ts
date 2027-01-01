import { expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { combineOutlineReviews } from "./bim-outline-review-combine";

test("exact outline reviews compose only across matching postimages", () => {
  const root = mkdtempSync(join(import.meta.dirname, "🗑️generated", "outline-combine-"));
  const sha = (bytes: Uint8Array) => Bun.SHA256.hash(bytes, "hex");
  try {
    const target = join(root, "store");
    mkdirSync(target);
    const path = "editor/plan.rs";
    const put = (name: string, before: string | null, source: string) => {
      const blob = Buffer.from(source);
      const after = sha(blob);
      writeFileSync(join(root, after), blob, { flag: "wx" });
      const review = join(root, name);
      const content = Buffer.from(JSON.stringify({ schema: "semio.bim.source-layer-review/v1",
        changes: [{ path, stage: "guest", source: "object", before, after }] }));
      writeFileSync(review, content, { flag: "wx" });
      return { review, pin: sha(content), objects: root, after };
    };
    const plan = put("plan.json", null, "plan");
    const section = put("section.json", plan.after, "plan plus section");
    const stale = put("stale.json", null, "stale branch");
    expect(JSON.parse(combineOutlineReviews([plan, section], target).toString()).changes)
      .toEqual([{ path, stage: "guest", source: "object", before: null, after: section.after }]);
    expect(readFileSync(join(target, section.after), "utf8")).toBe("plan plus section");
    expect(() => combineOutlineReviews([plan, stale], target)).toThrow("disagree");
    expect(() => combineOutlineReviews([{ ...plan, pin: "a".repeat(64) }, section], target)).toThrow("changed");
  } finally { rmSync(root, { recursive: true, force: true }); }
});
