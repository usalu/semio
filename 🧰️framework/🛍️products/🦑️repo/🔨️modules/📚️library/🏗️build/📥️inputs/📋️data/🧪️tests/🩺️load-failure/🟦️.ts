import { expect, test } from "bun:test";
import { declareLibraryBuildTestEnvelopeV1 } from "../../../../../🧪️testing/🪪️native-birth/🟦️.ts";
import { loadSourceInventoryImplementationV1, sourceInventoryLoadFailureV1 } from "../../📥️load/🟨️.mjs";
declareLibraryBuildTestEnvelopeV1({ suite: "build-inputs-selected" });

/** 🩺️ A Source module that cannot load reports the failing specifier and reason, with the import error as its cause. */
test("a broken inventory Source module load keeps the specifier, the reason and the cause", async () => {
  const broken = new URL("./🧫️broken/🟨️.mjs", import.meta.url), policy = new URL("../../../🧮️digest/📥️read/🧬️schema/🔣️.json", import.meta.url), owner = new URL("../../📥️load/🟨️.mjs", import.meta.url);
  const failure = await loadSourceInventoryImplementationV1(broken, policy, owner).then(() => undefined, error => error as Error);
  expect(failure).toBeInstanceOf(Error);
  expect(failure!.message).toContain("Captured inventory Source module load failed");
  expect(failure!.message).toContain("semio-missing-specifier-for-load-failure-test");
  expect(failure!.message).toContain("🟨️.mjs");
  expect(failure!.message).not.toContain("\n");
  expect(failure!.cause).toBeInstanceOf(Error);
  expect(String((failure!.cause as Error).message)).toContain("semio-missing-specifier-for-load-failure-test");
});

test("the reason is its first line only and is bounded", () => {
  const failure = sourceInventoryLoadFailureV1(new Error("first line\nsecond line " + "x".repeat(2000)), "/owner/source.mjs");
  expect(failure.message).toBe("Captured inventory Source module load failed: /owner/source.mjs: first line");
  const long = sourceInventoryLoadFailureV1(new Error("y".repeat(2000)), "s");
  expect(long.message.length).toBeLessThanOrEqual(120 + 300);
  expect(sourceInventoryLoadFailureV1("plain", "s").message.endsWith(": s: plain")).toBe(true);
});
