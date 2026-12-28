import type { StreamMuxJsonV1, StreamMuxServerV1 } from "../../../../../../../../🔨️modules/🚪️io/🔀️stream-mux/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };
import { parseScopedPluginRosterV1, type ScopedPluginRosterV1 } from "./🟦️.ts";

export const SCOPED_PLUGIN_ROSTER_ROUTE = schema.definitions.Protocol.const.route;
export type ScopedPluginRosterEvent = ScopedPluginRosterV1 | Readonly<{ schema: "semio.playground.scoped-plugin-roster-status/v1"; status: "unavailable" }>;

/** 📡️ Refreshes one run-scoped roster, cancelling superseded and closed reads. */
export function scopedPluginRosterStreamV1(read: (signal: AbortSignal) => Promise<ScopedPluginRosterV1>, emit: (event: ScopedPluginRosterEvent) => void): Readonly<{ refresh(): void; close(): void }> {
  let current: AbortController | undefined;
  let closed = false;
  const refresh = () => {
    if (closed) return;
    current?.abort();
    emit({ schema: "semio.playground.scoped-plugin-roster-status/v1", status: "unavailable" });
    const controller = current = new AbortController();
    const signal = AbortSignal.any([controller.signal, AbortSignal.timeout(schema.definitions.Protocol.const.maximumReadMs)]);
    void Promise.resolve().then(() => read(signal)).then(value => {
      if (closed || current !== controller || signal.aborted) return;
      const roster = parseScopedPluginRosterV1(value);
      if (new TextEncoder().encode(JSON.stringify(roster)).byteLength > schema.definitions.Protocol.const.maximumEncodedBytes) throw Error("scoped plugin roster exceeds transport bound");
      emit(roster);
    }).catch(() => {
      if (!closed && current === controller && !controller.signal.aborted) emit({ schema: "semio.playground.scoped-plugin-roster-status/v1", status: "unavailable" });
    });
  };
  return { refresh, close: () => { closed = true; current?.abort(); } };
}

/** 🪢️ Registers one empty-key, scoped roster watch on the owner server's mux. */
export function registerScopedPluginRosterV1(mux: Pick<StreamMuxServerV1, "route">, read: (signal: AbortSignal) => Promise<ScopedPluginRosterV1>): Readonly<{ refresh(): void; close(): void }> {
  const unavailable: ScopedPluginRosterEvent = { schema: "semio.playground.scoped-plugin-roster-status/v1", status: "unavailable" };
  let latest: ScopedPluginRosterEvent = unavailable;
  let refresh = (): void => {};
  let currentStop: (() => void) | undefined;
  const unroute = mux.route(SCOPED_PLUGIN_ROSTER_ROUTE, {
    admit: key => key === "",
    snapshot: () => latest as unknown as StreamMuxJsonV1,
    source: (_key, emit) => {
      const stream = scopedPluginRosterStreamV1(read, event => { latest = event; emit(event as unknown as StreamMuxJsonV1); });
      refresh = stream.refresh;
      stream.refresh();
      const stop = () => {
        if (refresh === stream.refresh) refresh = () => {};
        if (currentStop === stop) { currentStop = undefined; latest = unavailable; }
        stream.close();
      };
      currentStop = stop;
      return stop;
    },
  });
  return { refresh: () => refresh(), close: unroute };
}
