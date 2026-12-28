/** 🎥️ TiledMapHost screen view: the projection of the map window, fitted anew whenever a painted frame shows another camera or size. */
import { useEffect, useState } from "../../⚛️react-port/🟦️.ts";
import { mercatorView, type MapView } from "../🔭️map-view/🟦️.ts";
import { parseMapLonLat } from "../📐️map-parsing/🟦️.ts";
import type { MapCore2 } from "../🎞️map-render-effects/🟦️.ts";

export function useMapScreenView({ canvasRef, frameListenersRef, readContainerSize, rendererRef }: Pick<MapCore2, "canvasRef" | "frameListenersRef" | "readContainerSize" | "rendererRef">): MapView | null {
  const [view, setView] = useState<MapView | null>(null);
  useEffect(() => {
    let seen = "";
    const update = (): void => {
      const session = rendererRef.current?.session;
      if (!session) return;
      const next = `${session.cameraJson()}|${canvasRef.current?.width}x${canvasRef.current?.height}`;
      if (next === seen) return;
      const { w, h } = readContainerSize();
      const fitted = mercatorView((point) => parseMapLonLat(rendererRef.current?.session.lonLatAtScreenJson(point.x, point.y)), w, h);
      if (fitted) seen = next;
      setView(fitted);
    };
    const listeners = frameListenersRef.current;
    listeners.add(update);
    update();
    return () => { listeners.delete(update); };
  }, [canvasRef, frameListenersRef, readContainerSize, rendererRef]);
  return view;
}
