import { useRef, type ReactNode } from "../../⚛️react-port/🟦️.ts";
import { SharedBorderRow, useWindowBottomChromeInset } from "@semio-tech/ui-react";
import { surfaceControlProps } from "./🟦️.ts";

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

/** 🪟️ Keeps a surface's bottom controls clear of the window chrome in their own column. */
export function SurfaceBottomControlRail({ children }: { readonly children: ReactNode }) {
  const rail = useRef<HTMLDivElement>(null);
  useWindowBottomChromeInset(rail, true);
  return (
    <div ref={rail} data-slot="surface-bottom-control-rail" className="pointer-events-none absolute inset-y-0 left-0 z-40 flex min-h-0 max-w-full flex-col justify-end">
      <SharedBorderRow orientation="vertical" overlay="chip" {...surfaceControlProps} className="pointer-events-auto min-h-0 max-h-[50%] max-w-full">
        <div className="min-h-0 overflow-y-auto overscroll-contain">{children}</div>
      </SharedBorderRow>
    </div>
  );
}
