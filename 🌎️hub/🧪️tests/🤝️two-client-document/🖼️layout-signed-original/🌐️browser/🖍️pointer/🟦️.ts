import assert from "node:assert/strict";
import { isAbsolute } from "node:path";
import { signedLayoutBrowserOutputV1, signedLayoutBrowserSessionV1 } from "../🟦️.ts";
import { runSignedLayoutPointerJourneyV1 } from "./journey.mjs";
import type { SignedLayoutDisposableContinuationV1 } from "../../🏃️scenario.ts";

/** 🖍️ Runs the signed pointer witness against the caller's exact disposable document. */
export function signedLayoutPointerContinuationV1(options: Readonly<{ appOrigin: string; outDir: string }>): SignedLayoutDisposableContinuationV1 {
  const app = new URL(options.appOrigin);
  assert.ok(app.origin === options.appOrigin && (app.protocol === "http:" || app.protocol === "https:") && !app.username && !app.password);
  assert.ok(isAbsolute(options.outDir));
  return async scope => {
    scope.control.signal.throwIfAborted();
    assert.equal(scope.disposable, true, "the isolated fixture disposable document is required");
    const outDir = signedLayoutBrowserOutputV1(scope.diagnosticsRoot, options.outDir);
    const session = signedLayoutBrowserSessionV1(scope);
    await runSignedLayoutPointerJourneyV1({ appOrigin: options.appOrigin, outDir, session, spaceId: scope.spaceId, documentId: scope.documentId, disposableDocumentId: scope.documentId, signal: scope.control.signal });
    scope.control.signal.throwIfAborted();
  };
}
