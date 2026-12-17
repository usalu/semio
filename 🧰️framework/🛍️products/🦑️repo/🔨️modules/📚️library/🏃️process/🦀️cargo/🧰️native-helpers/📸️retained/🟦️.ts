import { AsyncLocalStorage } from "node:async_hooks";
import { join, resolve } from "node:path";
import { requireNativeBuildSchedulerCompatibilityV1 } from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts";
import { checkoutSnapshotBaseV1, checkoutSnapshotIdV1, requireCheckoutSnapshotRootV1, withExistingCheckoutSnapshotV1 } from "../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { requireIssuedResourceControlInvocationV1, type ScriptInvocation } from "@semio-tech/process/routing";
import { checkResourceLeaseControl, type ResourceLeaseControl } from "@semio-tech/process/leases";

type SchedulerScopeV1 = {
  readonly invocation: ScriptInvocation;
  readonly workspace: string;
  readonly productRoot: string;
  readonly schedulerRoot: string;
  live: boolean;
};
const schedulerScope = new AsyncLocalStorage<SchedulerScopeV1>();

/** 🧰️ Holds a separate exact scheduler cut while a retained product cut is built. */
export async function withRetainedCargoSchedulerV1<T>(
  workspace: string,
  invocation: ScriptInvocation,
  control: ResourceLeaseControl,
  productRoot: string,
  schedulerDigest: string,
  body: () => Promise<T>,
): Promise<T> {
  requireIssuedResourceControlInvocationV1(control, invocation);
  if (schedulerScope.getStore() || !/^[a-f0-9]{64}$/u.test(schedulerDigest)) throw Error("One exact retained scheduler cut required");
  const id = checkoutSnapshotIdV1(schedulerDigest);
  const schedulerRoot = join(checkoutSnapshotBaseV1(workspace), id);
  return withExistingCheckoutSnapshotV1(workspace, productRoot, control.signal, product =>
    withExistingCheckoutSnapshotV1(workspace, schedulerRoot, control.signal, async scheduler => {
      if (scheduler.digest !== schedulerDigest) throw Error("Exact retained scheduler source required");
      requireNativeBuildSchedulerCompatibilityV1({
        cwd: scheduler.root,
        originCwd: workspace,
        schedulerFromPreparedCut: true,
        environment: { ...process.env, SEMIO_BUILD_MODE: "release" },
      });
      const scope = { invocation, workspace: resolve(workspace), productRoot: product.root, schedulerRoot: scheduler.root, live: true };
      try {
        return await schedulerScope.run(scope, async () => {
          const value = await body();
          checkResourceLeaseControl(control);
          if ((await requireCheckoutSnapshotRootV1(productRoot, workspace)).digest !== product.digest) throw Error("Retained Cargo product source changed");
          if ((await requireCheckoutSnapshotRootV1(scheduler.root, workspace)).digest !== schedulerDigest) throw Error("Retained Cargo scheduler source changed");
          return value;
        });
      } finally { scope.live = false; }
    }));
}

/** 🔏️ Returns the independently held scheduler only for its original product and invocation. */
export function retainedCargoSchedulerRootV1(
  workspace: string,
  invocation: ScriptInvocation,
  control: ResourceLeaseControl,
  sourceRoot: string | undefined,
): string | undefined {
  const scope = schedulerScope.getStore();
  if (!scope || sourceRoot === undefined || scope.productRoot !== resolve(sourceRoot)) return undefined;
  requireIssuedResourceControlInvocationV1(control, invocation);
  if (!scope.live || scope.invocation !== invocation || scope.workspace !== resolve(workspace)) throw Error("Exact live retained scheduler custody required");
  checkResourceLeaseControl(control);
  return scope.schedulerRoot;
}
