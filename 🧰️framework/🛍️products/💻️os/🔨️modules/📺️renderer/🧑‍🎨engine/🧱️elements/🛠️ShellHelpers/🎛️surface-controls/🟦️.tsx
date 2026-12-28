import type { ReactNode } from "../../⚛️react-port/🟦️.ts";

/** 🗄️ Reserves space below the surface overlays when a toolbar is visible. */
export function SurfaceControlStack({ toolbar, children }: { readonly toolbar?: ReactNode; readonly children: ReactNode }) {
  if (!toolbar) return <>{children}</>;
  return (
    <div data-slot="surface-control-stack" className="pointer-events-none absolute inset-0 grid min-w-0" style={{ gridTemplateRows: "minmax(0, 1fr) fit-content(50%)" }}>
      <div className="relative min-h-0 min-w-0">{children}</div>
      <div className="min-h-0 min-w-0 overflow-y-auto overscroll-contain">{toolbar}</div>
    </div>
  );
}
