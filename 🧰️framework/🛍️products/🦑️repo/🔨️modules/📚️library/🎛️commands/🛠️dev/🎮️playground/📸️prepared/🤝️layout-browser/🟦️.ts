import { withRequestedIssuedResourceControlV1 } from "@semio-tech/process/routing";
import type { ResourceLeaseControl } from "@semio-tech/process/leases";
import type { PlaygroundSourceCutV1, PlaygroundSourceOverlayV1 } from "../../../📸️cut/🟦️.ts";
import { readPreparedLayoutHubOriginV1, type PreparedLayoutListenerV1 } from "../../../📸️cut/📨️layout-ready/🟦️.ts";

export type LayoutReadyBody = (listener: PreparedLayoutListenerV1, control: ResourceLeaseControl) => Promise<void>;
type StartPreparedLayout = (hubOrigin: string, ready: LayoutReadyBody, signal?: AbortSignal) => Promise<void>;
type PreparedLayoutWork = (control: ResourceLeaseControl, withListener: StartPreparedLayout) => Promise<void>;
export type PreparedLayoutBrowserV1 = (control: ResourceLeaseControl, withListener: StartPreparedLayout, cut: PlaygroundSourceCutV1, overlay: PlaygroundSourceOverlayV1) => Promise<void>;

/** 🤝️ Keeps the verified Hub and Layout child together under the same retained cut. */
export async function withPreparedLayoutBrowserLifetimeV1(
  control: ResourceLeaseControl,
  work: PreparedLayoutWork,
  serve: (hubOrigin: string, ready: LayoutReadyBody, control: ResourceLeaseControl) => Promise<void>,
): Promise<void> {
  const stop = new AbortController();
  let active: Promise<void> | undefined;
  try {
    await work(control, (origin, ready, signal) => {
      if (stop.signal.aborted || active) throw Error("One prepared Layout listener required");
      const hubOrigin = readPreparedLayoutHubOriginV1(origin);
      const lifetime = signal ? AbortSignal.any([signal, stop.signal]) : stop.signal;
      active = withRequestedIssuedResourceControlV1(control, 0, phase => serve(hubOrigin, ready, phase), lifetime);
      void active.catch(() => {});
      return active;
    });
    if (!active) throw Error("Prepared Layout browser work did not start its listener");
    await active;
  } finally {
    stop.abort(Error("Prepared Layout browser work ended"));
    await active?.catch(() => {});
  }
}

