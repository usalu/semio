import assert from "node:assert/strict";
import { signedPagedImageFixtureV1 } from "./paged-fixture.mjs";
import { isAbsolute, join, relative, resolve, sep } from "node:path";
import outputSchema from "./output.schema.json" with { type: "json" };
import { HUB_SESSION_CAPABILITY_STORAGE_KEY_V1, parseHubOriginV1, parseHubSessionCapabilityV1, writeHubSessionCapabilityV1 } from "@semio-tech/framework/directory/sign-in";
import { runSignedLayoutOriginalJourneyV1 } from "./journey.mjs";
import type { SignedLayoutContinuationV1 } from "../🏃️scenario.ts";

type Scope = Parameters<SignedLayoutContinuationV1>[0];

/** 🎫️ Binds the verified browser author to the exact original Hub session. */
export function signedLayoutBrowserSessionV1(scope: Scope, now = Date.now()) {
  const origin = parseHubOriginV1(scope.origin);
  assert.equal(origin, scope.origin);
  assert.ok(scope.spaceId && scope.documentId && scope.actorId);
  assert.equal(scope.plan.scope.spaceId, scope.spaceId);
  assert.equal(scope.plan.scope.documentId, scope.documentId);
  assert.ok(scope.browserAuthor.expiresAt > now);
  const author = { origin, token: scope.browserAuthor.token, userId: scope.browserAuthor.userId };
  const values = new Map<string, string>();
  writeHubSessionCapabilityV1({ setItem: (key, value) => { values.set(key, value); }, getItem: key => values.get(key) ?? null }, author);
  const encoded = values.get(HUB_SESSION_CAPABILITY_STORAGE_KEY_V1);
  assert.ok(encoded);
  const session = parseHubSessionCapabilityV1(encoded, origin);
  assert.ok(session);
  return Object.freeze(session);
}

/** 📁️ Bounds the signed journey outputs to the caller's diagnostic directory. */
export function signedLayoutBrowserOutputV1(diagnosticsRoot: string, outDir: string): string {
  assert.ok(isAbsolute(diagnosticsRoot) && isAbsolute(outDir));
  const root = resolve(diagnosticsRoot), output = resolve(outDir), child = relative(root, output);
  assert.ok(child && !isAbsolute(child) && child !== ".." && !child.startsWith(".." + sep));
  const paths = [output, join(output, "report.json"), join(output, "failure.png"), join(output, "original.svg"), join(output, "package.zip"), join(output, "downloads"), join(output, "downloads", "a".repeat(36))];
  assert.ok(paths.every(path => path.length <= outputSchema.maxUtf16Units), "browser output path exceeds 256 UTF-16 units");
  return output;
}

/** 🖼️ Borrows the signed Hub scope for the managed original, paint and Package journey. */
export function signedLayoutBrowserContinuationV1(options: Readonly<{ appOrigin: string; outDir: string }>): SignedLayoutContinuationV1 {
  const app = new URL(options.appOrigin);
  assert.ok(app.origin === options.appOrigin && (app.protocol === "http:" || app.protocol === "https:") && !app.username && !app.password);
  assert.ok(isAbsolute(options.outDir));
  return async scope => {
    scope.control.signal.throwIfAborted();
    const outDir = signedLayoutBrowserOutputV1(scope.diagnosticsRoot, options.outDir);
    const session = signedLayoutBrowserSessionV1(scope);
    const fixture = signedPagedImageFixtureV1();
    await runSignedLayoutOriginalJourneyV1({ appOrigin: options.appOrigin, outDir, fixture, session, spaceId: scope.spaceId, documentId: scope.documentId, signal: scope.control.signal });
    scope.control.signal.throwIfAborted();
  };
}
