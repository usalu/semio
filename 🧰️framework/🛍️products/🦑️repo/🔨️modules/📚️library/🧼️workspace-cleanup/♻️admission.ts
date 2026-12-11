import { sameCallerCheckoutV1 } from "../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import { requireIssuedScriptInvocationV1, type ScriptInvocation } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";

/** 🪪️ Admits only the no-argument cleanup request owned by the implementation checkout. */
export function requirePreservationRequestV1(invocation: ScriptInvocation, implementationRoot: string, segments: readonly string[]): void {
  requireCleanupCheckout(invocation, implementationRoot);
  if (segments.length !== 0) throw Error("No dependency-preservation arguments are accepted");
}

/** 🧹️ Admits the two forms of the native cleanup cache request. */
export function requireCachePruneRequestV1(invocation: ScriptInvocation, implementationRoot: string, segments: readonly string[]): void {
  requireCleanupCheckout(invocation, implementationRoot);
  if (segments.length > 1 || (segments.length === 1 && segments[0] !== "--dry-run")) throw Error("Cleanup cache pruning accepts only --dry-run");
}

function requireCleanupCheckout(invocation: ScriptInvocation, implementationRoot: string): void {
  requireIssuedScriptInvocationV1(invocation);
  if (!sameCallerCheckoutV1(invocation.capabilities, implementationRoot)) throw Error("The cleanup caller must own this checkout");
}
