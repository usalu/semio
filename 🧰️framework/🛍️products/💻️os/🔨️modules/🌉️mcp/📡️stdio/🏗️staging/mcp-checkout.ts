import { resolve } from "node:path";
import { withExistingCheckoutSnapshotV1 } from "../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { requireIssuedResourceControlInvocationV1, requireIssuedResourceControlDescendantV1, type ScriptInvocation } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { checkResourceLeaseControl, type ResourceLeaseControl } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import { readNativeCallerAuthorityV1, sameCallerCheckoutV1 } from "../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";

declare const brand: unique symbol;
export type HeldMcpCheckoutV1 = Readonly<{ readonly [brand]: true }>;
type Facts = Readonly<{ workspace: string; sourceRoot: string; sourceDigest: string; mode: "prototype" | "release" }>;
type Scope = Facts & Readonly<{ invocation: ScriptInvocation; control: ResourceLeaseControl }>;
const scopes = new WeakMap<object, Scope>();

/** 🔐️ Requires the original invocation and its live descendant control for this exact held checkout. */
export function requireHeldMcpCheckoutV1(handle: unknown, invocation: ScriptInvocation, control: ResourceLeaseControl): Facts {
  const scope = handle && typeof handle === "object" ? scopes.get(handle) : undefined;
  if (!scope || scope.invocation !== invocation) throw Error("Live original MCP checkout custody required");
  requireIssuedResourceControlInvocationV1(control, invocation);
  requireIssuedResourceControlDescendantV1(scope.control, control);
  checkResourceLeaseControl(scope.control);
  checkResourceLeaseControl(control);
  const authority = readNativeCallerAuthorityV1(invocation.capabilities);
  if (!sameCallerCheckoutV1(authority.original, scope.workspace) || authority.original.buildMode !== scope.mode) throw Error("Exact original MCP checkout authority required");
  return Object.freeze({ workspace: scope.workspace, sourceRoot: scope.sourceRoot, sourceDigest: scope.sourceDigest, mode: scope.mode });
}

/** 📸️ Borrows one verified managed checkout for the original invocation's scoped lifetime. */
export async function withHeldMcpCheckoutV1<T>(workspace: string, invocation: ScriptInvocation, control: ResourceLeaseControl, sourceRoot: string, body: (handle: HeldMcpCheckoutV1, control: ResourceLeaseControl) => Promise<T>): Promise<T> {
  requireIssuedResourceControlInvocationV1(control, invocation);
  checkResourceLeaseControl(control);
  const authority = readNativeCallerAuthorityV1(invocation.capabilities);
  if (workspace !== resolve(workspace) || sourceRoot !== resolve(sourceRoot) || workspace === sourceRoot || !sameCallerCheckoutV1(authority.original, workspace) || typeof body !== "function") throw Error("Exact original MCP checkout request required");
  const mode = authority.original.buildMode;
  return withExistingCheckoutSnapshotV1(workspace, sourceRoot, control.signal, async snapshot => {
    if (snapshot.root !== sourceRoot || snapshot.origin !== workspace) throw Error("Exact managed MCP checkout receipt required");
    const handle = Object.freeze({}) as HeldMcpCheckoutV1;
    scopes.set(handle, { invocation, control, workspace, sourceRoot, sourceDigest: snapshot.digest, mode });
    try {
      const result = await body(handle, control);
      requireHeldMcpCheckoutV1(handle, invocation, control);
      return result;
    } finally { scopes.delete(handle); }
  });
}
