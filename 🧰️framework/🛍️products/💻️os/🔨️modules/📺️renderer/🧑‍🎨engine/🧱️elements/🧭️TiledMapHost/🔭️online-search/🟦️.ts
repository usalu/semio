/** 🔭️ TiledMapHost online search: one abortable geocoder request at a time, started only by `ask`. */
import { useCallback, useEffect, useRef, useState } from "../../⚛️react-port/🟦️.ts";
import type { MapGeocoder, MapGeocoderReply, MapGeocoderRequest } from "../🌐️geocoder/🟦️.ts";

export type MapOnlineSearchState = { readonly status: "idle" } | { readonly status: "searching" } | ({ readonly status: "answered" } & MapGeocoderReply);
const IDLE: MapOnlineSearchState = { status: "idle" };

export function useMapOnlineSearch(geocoder: MapGeocoder | undefined) {
  const [state, setState] = useState<MapOnlineSearchState>(IDLE);
  const running = useRef<AbortController | null>(null);
  const reset = useCallback(() => {
    running.current?.abort();
    running.current = null;
    setState(IDLE);
  }, []);
  useEffect(() => () => running.current?.abort(), []);
  const ask = useCallback((query: string, request: Omit<MapGeocoderRequest, "signal">) => {
    if (!geocoder) return;
    running.current?.abort();
    const controller = new AbortController();
    running.current = controller;
    setState({ status: "searching" });
    void geocoder.search(query, { ...request, signal: controller.signal }).then(
      (reply) => { if (running.current === controller) setState({ status: "answered", ...reply }); },
      () => { if (running.current === controller) setState({ status: "answered", failure: "unavailable" }); },
    );
  }, [geocoder]);
  return { ask, reset, state };
}
