/** 🖥️ Short terrain panes scroll as one column. Taller panes keep the compass and readout below the settings. */
import { surfaceControlProps } from "../../🛠️ShellHelpers/🎛️surface-controls/🟦️.ts";
import { SharedBorderRow, useWindowBottomChromeInset } from "@semio-tech/ui-react";
import { useId, useRef, useState, type ReactNode } from "../../⚛️react-port/🟦️.ts";

export function WorldTerrainHud({ locale, anchor, children, feedback }: { readonly feedback?: ReactNode; readonly locale?: string; readonly anchor: ReactNode; readonly children: ReactNode }) {
  const viewport = useRef<HTMLDivElement>(null);
  useWindowBottomChromeInset(viewport, true);
  const [expanded, setExpanded] = useState(true);
  const id = useId();
  const language = locale?.toLowerCase().split(/[-_]/u)[0];
  const title = language === "en" ? "Terrain controls" : language === "de" ? "Geländesteuerung" : "Terrain controls / Geländesteuerung";
  return (
    <div
      ref={viewport}
      data-slot="terrain-hud"
      className="pointer-events-none absolute right-0 z-40 flex min-h-0 w-72 max-w-full [container-type:size] flex-col justify-end"
      style={{
        top: "calc(max(var(--window-chrome-top-start, 0px), var(--window-chrome-top-end, 0px)) + var(--spacing-single))",
        bottom: 0,
      }}
      {...surfaceControlProps}
    >
      <SharedBorderRow orientation="vertical" className="pointer-events-auto min-h-0 max-h-full bg-background/90 text-foreground [overflow-wrap:anywhere]">
        <div className="flex min-h-0 flex-col [@container(max-height:10rem)]:overflow-y-auto [@container(max-height:10rem)]:overscroll-contain">
          {feedback}
          <button type="button" data-shared-border-cell="" aria-expanded={expanded} aria-controls={id} onClick={() => setExpanded(value => !value)} className="flex min-h-6 shrink-0 items-center justify-between px-single py-1 text-xs font-medium hover:bg-muted pointer-coarse:min-h-11">
            {title}<span aria-hidden="true">{expanded ? "▾" : "▸"}</span>
          </button>
          <SharedBorderRow data-shared-border-cell="" id={id} framed={false} orientation="vertical" className="min-h-0 overflow-y-auto overscroll-contain [@container(max-height:10rem)]:shrink-0 [@container(max-height:10rem)]:overflow-visible" style={{ display: expanded ? undefined : "none" }}>
            <SharedBorderRow framed={false} orientation="vertical" data-shared-border-cell="" data-slot="terrain-hud-scroll" className="min-h-0 overflow-y-auto overscroll-contain [@container(max-height:15rem)]:shrink-0 [@container(max-height:15rem)]:overflow-visible">{children}</SharedBorderRow>
            <SharedBorderRow framed={false} orientation="vertical" data-shared-border-cell="" data-slot="terrain-hud-anchor" className="min-h-0 max-h-[60%] shrink-0 overflow-y-auto overscroll-contain [@container(max-height:15rem)]:max-h-none [@container(max-height:15rem)]:overflow-visible">{anchor}</SharedBorderRow>
          </SharedBorderRow>
        </div>
      </SharedBorderRow>
    </div>
  );
}
