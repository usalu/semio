/** 🧭️ TiledMapHost navigation: the camera moves of the on-map controls and the place search, and the temporary mark they leave. The document is never changed. */
import { useCallback, useRef, useState } from "../../⚛️react-port/🟦️.ts";
import type { MapExtent } from "../🌐️geocoder/🟦️.ts";
import { locateMapViewer, type MapLocationFailure } from "../📍️map-location/🟦️.ts";
import { parseMapLonLat, type MapFraming, type MapLonLat } from "../📐️map-parsing/🟦️.ts";
import type { MapCore3 } from "../👆️map-pointer/🟦️.ts";

/** 📌️ A temporarily marked place; `accuracy` is the radius in metres of the viewer's own position. */
export type MapMark = { readonly at: MapLonLat; readonly label: string | null; readonly accuracy?: number };
export type MapLocationState = "idle" | "locating" | MapLocationFailure;

const ZOOM_STEP_PX = 220;
const CLOSEST_ZOOM = 100_000_000;
const SMALLEST_SPAN = 4e-5;
const METRES_PER_DEGREE = 111_320;
const MAX_LATITUDE = 85.051_128_78;

const worldY = (lat: number): number => Math.log(Math.tan(Math.PI / 4 + (Math.max(-MAX_LATITUDE, Math.min(MAX_LATITUDE, lat)) * Math.PI) / 360)) / Math.PI;

/** 🖼️ The framing request showing `extent`; an extent with `west` beyond `east` crosses the antimeridian. The camera's vertical axis points down, the world's up. */
export function mapExtentFraming([west, south, east, north]: MapExtent): MapFraming {
  const width = east - west + (east < west ? 360 : 0);
  const centre = ((((west + width / 2 + 180) % 360) + 360) % 360) - 180;
  const [bottom, top] = [worldY(south), worldY(north)];
  return { x: centre / 180, y: -(bottom + top) / 2, zoom: CLOSEST_ZOOM, span: [Math.max(SMALLEST_SPAN, width / 180), Math.max(SMALLEST_SPAN, top - bottom)], keep: false, focus: false };
}

/** ⭕️ The box reaching `metres` around `at`. */
export function mapExtentAround([lon, lat]: MapLonLat, metres: number): MapExtent {
  const tall = metres / METRES_PER_DEGREE;
  const wide = Math.min(180, tall / Math.max(0.01, Math.cos((lat * Math.PI) / 180)));
  return [lon - wide, lat - tall, lon + wide, lat + tall];
}

/** 🕹️ Zoom, whole world, extent and own position, each published like a camera move made on the map. */
export function useMapNavigation(core: MapCore3) {
  const { mirrorSessionCameraToReact, readContainerSize, rendererRef, userAdjustedCameraRef } = core;
  const [mark, setMark] = useState<MapMark | null>(null);
  const [location, setLocation] = useState<MapLocationState>("idle");
  const locating = useRef(0);

  const move = useCallback((apply: (renderer: NonNullable<typeof rendererRef.current>) => void) => {
    const renderer = rendererRef.current;
    if (!renderer?.session.rendererReady()) return;
    userAdjustedCameraRef.current = true;
    apply(renderer);
    mirrorSessionCameraToReact();
    renderer.scheduleRefreshTiles();
  }, [mirrorSessionCameraToReact, rendererRef, userAdjustedCameraRef]);

  const zoom = useCallback((direction: 1 | -1) => move(({ session }) => {
    const { w, h } = readContainerSize();
    session.wheelScreen(w / 2, h / 2, -direction * ZOOM_STEP_PX);
  }), [move, readContainerSize]);
  const showWorld = useCallback(() => move(({ session }) => session.fitWorldCamera()), [move]);
  const showExtent = useCallback((extent: MapExtent) => move((renderer) => void renderer.frameCameraInSession(mapExtentFraming(extent))), [move]);

  const centre = useCallback((): MapLonLat | null => {
    const { w, h } = readContainerSize();
    return parseMapLonLat(rendererRef.current?.session.lonLatAtScreenJson(w / 2, h / 2));
  }, [readContainerSize, rendererRef]);

  const locate = useCallback(async () => {
    const asked = ++locating.current;
    setLocation("locating");
    const reply = await locateMapViewer();
    if (asked !== locating.current) return;
    if ("failure" in reply) return setLocation(reply.failure);
    const { at, accuracy } = reply.position;
    setLocation("idle");
    setMark({ at, accuracy, label: null });
    showExtent(mapExtentAround(at, Math.max(accuracy, 100)));
  }, [showExtent]);
  const dismissLocation = useCallback(() => {
    locating.current++;
    setLocation("idle");
  }, []);

  return { centre, dismissLocation, locate, location, mark, setMark, showExtent, showWorld, zoom };
}

export type MapNavigation = ReturnType<typeof useMapNavigation>;
