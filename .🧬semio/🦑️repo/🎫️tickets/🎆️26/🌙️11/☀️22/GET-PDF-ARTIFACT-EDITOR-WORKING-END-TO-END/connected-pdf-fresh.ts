import { withCheckoutSnapshotV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";

/** 🎯️ Requires the complete journey to own its one newly captured source cut. */
export function requireFreshConnectedRequestV1(args: readonly string[], environment: Readonly<Record<string, string | undefined>>): void {
 if (args.length || environment.PDF_CONNECTED_SOURCE_ROOT || environment.PDF_CONNECTED_SNAPSHOT_SOURCES) throw Error("Fresh connected PDF requires the full journey without another source selection");
}

/** 🧷️ Keeps a fresh managed checkout cut held for the complete connected journey. */
export async function withFreshConnectedSourceV1<T>(workspace: string, signal: AbortSignal, run: (sourceRoot: string) => Promise<T>, capture: typeof withCheckoutSnapshotV1 = withCheckoutSnapshotV1): Promise<T> {
 signal.throwIfAborted();
 return capture({ workspace, signal, onProgress: event => { signal.throwIfAborted(); process.stderr.write(event.text + "\n"); } }, async snapshot => {
  signal.throwIfAborted();
  process.stderr.write(`Connected PDF source ${snapshot.digest} at ${snapshot.root}\n`);
  return run(snapshot.root);
 });
}
