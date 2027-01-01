import { stat } from "node:fs/promises";
import { join } from "node:path";
import { checkoutSnapshotProtocolV1, requireCheckoutSnapshotRootV1, visitCheckoutSnapshotRowLinesV1 } from "../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { checkoutDeviceOfV1 } from "../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🏠️short-base/🟦️.ts";
import { type ScriptInvocation } from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { type ResourceLeaseControl } from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import { landOverlayBaseV1 } from "../../../../🏗️build/🚉️land/🏠️overlay-base/🟦️.ts";
import { requireFrozenReleaseSourceLaneV1, type FrozenReleaseSourceLaneV1 } from "../../../../⚡️caching/📦️artifacts/🏗️native-build/🧊️release-lane/🟦️.ts";
import { shortLandOverlayProjectedRootV1, withShortLandSourceOverlayV1 } from "../../📸️cut/🪟️overlay/📏️short/🟦️.ts";
import { materializePlaygroundSourceOverlayV1 } from "../../📸️cut/🪟️overlay/🟦️.ts";
import overlaySchema from "../../📸️cut/🪟️overlay/🧬️schema/🔣️.json" with { type: "json" };


/** 🧊️ Runs Vite from the held release sources with workspace packages bound inside a short private overlay. */
export async function withFrozenBrowserFrontendV1<T>(
  workspace: string,
  invocation: ScriptInvocation,
  control: ResourceLeaseControl,
  lane: FrozenReleaseSourceLaneV1,
  body: (root: string, environment: Readonly<Record<string, string>>) => Promise<T>,
): Promise<T> {
  const cut = requireFrozenReleaseSourceLaneV1(invocation, lane, control);
  const snapshot = await requireCheckoutSnapshotRootV1(cut.sourceRoot, workspace);
  if (snapshot.digest !== cut.sourceDigest) throw Error("Exact frozen browser frontend source required");
  const protocol = checkoutSnapshotProtocolV1();
  const configured = shortLandOverlayProjectedRootV1(workspace);
  const availableUnits = overlaySchema.definitions.Policy.const.maximumPathCharacters - configured.length - 1;
  let needsShorterPath = false;
  const rows = await stat(join(cut.sourceRoot, protocol.rowsName));
  const observed = await visitCheckoutSnapshotRowLinesV1(cut.sourceRoot, rows.size, control.signal, line => {
    if ((line.split("\t", 2)[1]?.length ?? 0) > availableUnits) needsShorterPath = true;
  });
  if (observed.digest !== cut.sourceDigest) throw Error("Frozen browser frontend source rows changed");

  const defaultLayout = { ...process.env };
  delete defaultLayout[protocol.shortBase.variable];
  const shorter = landOverlayBaseV1(workspace, defaultLayout);
  const layout = needsShorterPath && shorter.length < landOverlayBaseV1(workspace).length
    && checkoutDeviceOfV1(shorter) === checkoutDeviceOfV1(cut.sourceRoot) ? defaultLayout : process.env;
  return withShortLandSourceOverlayV1(workspace, cut.sourceRoot, snapshot, control, async root => {
    await materializePlaygroundSourceOverlayV1(workspace, cut.sourceRoot, snapshot.digest, root, control);
    requireFrozenReleaseSourceLaneV1(invocation, lane, control);
    const result = await body(root, {
      SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT: workspace,
      SEMIO_WORKSPACE_ROOT: root,
      REPO_ROOT: workspace,
    });
    requireFrozenReleaseSourceLaneV1(invocation, lane, control);
    console.log(`Frozen browser frontend compiled from ${snapshot.digest}`);
    return result;
  }, layout);
}
