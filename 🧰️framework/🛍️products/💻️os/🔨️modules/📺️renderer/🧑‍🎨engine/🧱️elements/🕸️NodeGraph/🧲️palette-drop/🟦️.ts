/** 🧲️ Drops of catalogue rows on a graph: the catalogue drags with the pointer, so mouse, pen and touch release over the canvas instead of raising a browser `drop`. */
import { useEffect, useRef, type RefObject } from "../../⚛️react-port/🟦️.ts";
import { useCatalogueDrag } from "@semio-tech/ui-react";

/** 🎯️ Hands the payload of a catalogue row released over `container`, and nothing lying above it, to `place` with the point in the window. */
export function useGraphPaletteDrop(container: RefObject<HTMLElement | null>, place: (payload: string, clientX: number, clientY: number) => void): void {
  const transfer = useCatalogueDrag();
  const placeRef = useRef(place);
  placeRef.current = place;
  useEffect(() => {
    const release = (event: PointerEvent): void => {
      const data = transfer.pointer(event);
      const over = data && document.elementFromPoint(event.clientX, event.clientY);
      if (over && container.current?.contains(over)) placeRef.current(data.payload, event.clientX, event.clientY);
    };
    window.addEventListener("pointerup", release, true);
    return () => window.removeEventListener("pointerup", release, true);
  }, [container, transfer]);
}
