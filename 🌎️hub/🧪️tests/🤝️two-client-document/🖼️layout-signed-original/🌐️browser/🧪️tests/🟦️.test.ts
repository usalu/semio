import { describe, expect, it } from "bun:test";
import { join, resolve } from "node:path";
import { signedLayoutBrowserContinuationV1, signedLayoutBrowserSessionV1, signedLayoutBrowserOutputV1 } from "../🟦️.ts";
import type { SignedLayoutContinuationV1 } from "../../🏃️scenario.ts";

const scope = {
  origin: "http://127.0.0.1:8080", spaceId: "space:1", documentId: "doc:1", actorId: "actor:1",
  plan: { scope: { spaceId: "space:1", documentId: "doc:1" } },
  browserAuthor: { token: `session.v1.${"a".repeat(32)}.${"b".repeat(64)}`, userId: "browser:1", expiresAt: 200 },
} as unknown as Parameters<SignedLayoutContinuationV1>[0];

describe("signed Layout browser custody", () => {
  it("uses the verified author in the real Hub session codec", () => {
    expect(signedLayoutBrowserSessionV1(scope, 100)).toEqual({ origin: scope.origin, token: scope.browserAuthor.token, userId: scope.browserAuthor.userId });
    expect(() => signedLayoutBrowserSessionV1({ ...scope, documentId: "other" }, 100)).toThrow();
    expect(() => signedLayoutBrowserSessionV1({ ...scope, browserAuthor: { ...scope.browserAuthor, token: "bad" } }, 100)).toThrow();
    expect(() => signedLayoutBrowserSessionV1(scope, 200)).toThrow();
  });
  it("keeps every browser output under the scoped diagnostic root and 256 UTF-16 units", () => {
    const root = resolve("signed-layout-owned"), output = join(root, "browser");
    expect(signedLayoutBrowserOutputV1(root, output)).toBe(output);
    expect(() => signedLayoutBrowserOutputV1(root, resolve("signed-layout-else", "browser"))).toThrow();
    expect(() => signedLayoutBrowserOutputV1(root, join(root, "..", "else"))).toThrow();
    const prefix = join(root, "p"), remaining = 256 - join(prefix, "downloads", "a".repeat(36)).length;
    expect(remaining).toBeGreaterThan(0);
    const limit = prefix + "a".repeat(remaining);
    expect(signedLayoutBrowserOutputV1(root, limit)).toBe(limit);
    expect(() => signedLayoutBrowserOutputV1(root, limit + "a")).toThrow();
    expect(() => signedLayoutBrowserOutputV1(root, limit + "🧬")).toThrow();
  });
  it("requires a canonical application origin and an absolute caller output", () => {
    expect(() => signedLayoutBrowserContinuationV1({ appOrigin: "http://localhost:3000/path", outDir: resolve("signed-layout-out") })).toThrow();
    expect(() => signedLayoutBrowserContinuationV1({ appOrigin: "http://localhost:3000", outDir: "relative" })).toThrow();
  });
});
