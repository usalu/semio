/** 🕳️ One quiet line over an empty drawing that says how to begin: page text only, never part of the drawing or an export. */
import { useLabel } from "@semio-tech/ui-react";
import * as React from "react";
import { canvasOutlineV1 } from "../🌳️outline/🟦️.tsx";

const IDLE_KEYS: ReadonlySet<string> = new Set(["Tab", "Shift", "Control", "Alt", "Meta"]);

export function CanvasEmptyHintV1({ layersJson, surface }: { readonly layersJson: string | undefined; readonly surface: React.RefObject<HTMLElement | null> }): React.ReactElement | null {
  const words = useLabel("ui.host.emptyDrawing");
  const empty = canvasOutlineV1(layersJson)?.total === 0;
  const [used, setUsed] = React.useState(false);
  if (used && !empty) setUsed(false);
  React.useEffect(() => {
    const host = surface.current;
    if (!host || !empty || used) return;
    const use = (event: Event) => {
      if (!(event instanceof KeyboardEvent && IDLE_KEYS.has(event.key))) setUsed(true);
    };
    const inputs = ["pointerdown", "keydown", "drop"] as const;
    for (const input of inputs) host.addEventListener(input, use, true);
    return () => {
      for (const input of inputs) host.removeEventListener(input, use, true);
    };
  }, [surface, empty, used]);
  if (!empty || used) return null;
  return (
    <p data-canvas-empty-hint="" className="pointer-events-none absolute inset-x-0 top-1/2 m-0 -translate-y-1/2 px-double text-center text-sm text-muted-foreground">
      {words}
    </p>
  );
}
