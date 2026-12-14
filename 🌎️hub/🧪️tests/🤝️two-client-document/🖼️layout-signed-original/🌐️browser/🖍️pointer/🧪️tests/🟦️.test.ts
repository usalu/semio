import { expect, it } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { signedLayoutPointerContinuationV1 } from "../🟦️.ts";
import { runSignedLayoutPointerJourneyV1 } from "../journey.mjs";
import type { SignedLayoutDisposableContinuationV1 } from "../../../🏃️scenario.ts";

it("refuses an unmarked fixture and a mismatched document before launching a browser", async () => {
  const control = { signal: new AbortController().signal };
  const continuation = signedLayoutPointerContinuationV1({ appOrigin: "http://127.0.0.1:8080", outDir: resolve("owned", "pointer") });
  await expect(continuation({ control, documentId: "other" } as unknown as Parameters<SignedLayoutDisposableContinuationV1>[0])).rejects.toThrow("isolated fixture disposable document");
  await expect(runSignedLayoutPointerJourneyV1({ appOrigin: "http://127.0.0.1:8080", session: { origin: "http://127.0.0.1:8080", token: "unused", userId: "unused" }, spaceId: "s", documentId: "other", disposableDocumentId: "expected", outDir: resolve("unused") })).rejects.toThrow("exact disposable document");
});

it("retains the pointer, actor, persisted batch and SVG witness stages", () => {
  const source = readFileSync(new URL("../journey.mjs", import.meta.url), "utf8");
  for (const token of ["documentSocketIdentity(", "acceptedAction(", "gestureCornerWitness(", "persistedDocumentBatch(", "drawingSvgGeometry", "assert.equal(additions.length, 1"]) {
    expect(source).toContain(token);
  }
  expect(source).toContain('signal?.addEventListener("abort", close');
  expect(source).not.toContain("SEMIO_SIGNED_SESSION_CAPABILITY");
  expect(source).not.toContain("process.env");
});
