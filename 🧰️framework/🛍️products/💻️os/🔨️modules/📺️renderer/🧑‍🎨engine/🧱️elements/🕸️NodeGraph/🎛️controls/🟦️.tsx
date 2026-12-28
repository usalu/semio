import { SharedBorderRow } from "@semio-tech/ui-react";
import type { ReactNode } from "../../⚛️react-port/🟦️.ts";

/** 🎛️ One stationary frame for the controls of a graph pane. */
export function GraphControls({ children }: { readonly children: ReactNode }) {
  return (
    <SharedBorderRow
      orientation="vertical"
      data-graph-controls=""
      overlay="chip"
      style={{ position: "absolute" }}
      className="left-0 top-0 z-50 max-h-[66%] w-fit max-w-full text-xs text-foreground"
      onPointerDown={(event) => event.stopPropagation()}
      onDoubleClick={(event) => event.stopPropagation()}
      onWheel={(event) => event.stopPropagation()}
    >
      <div className="min-h-0 overflow-auto overscroll-contain">{children}</div>
    </SharedBorderRow>
  );
}
