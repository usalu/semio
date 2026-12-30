import { useRef, type ReactNode } from "../../⚛️react-port/🟦️.ts";
import { useWindowBottomChromeInset } from "@semio-tech/ui-react";

/** 🗄️ Reserves space below the surface overlays when a toolbar is visible, above the window's own bottom rows. The elements
 * around `children` stay the same with and without one, so a toolbar arriving or leaving never remounts the surface; a row once
 * shown stays. */
export function SurfaceControlStack({ toolbar, children }: { readonly toolbar?: ReactNode; readonly children: ReactNode }) {
  const shown = useRef(false);
  const stack = useRef<HTMLDivElement>(null);
  shown.current ||= Boolean(toolbar);
  const stacked = shown.current;
  useWindowBottomChromeInset(stack, stacked);
  return (
    <div ref={stack} data-slot={stacked ? "surface-control-stack" : undefined} className={stacked ? "pointer-events-none absolute inset-0 grid min-w-0" : "contents"} style={stacked ? { gridTemplateRows: "minmax(0, 1fr) fit-content(50%)" } : undefined}>
      <div className={stacked ? "relative min-h-0 min-w-0" : "contents"}>{children}</div>
      {toolbar}
    </div>
  );
}
