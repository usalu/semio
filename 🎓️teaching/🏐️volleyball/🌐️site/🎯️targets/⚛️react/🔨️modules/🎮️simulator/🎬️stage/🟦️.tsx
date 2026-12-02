/** 🎬️ The stage: the 3D view and the 2D tactics board of one snapshot, the view switcher with its keyboard shortcuts 1–7 and the caption of the moment.
 *
 * Layout `auto` shows both side by side where the stage is wide, else the 3D view; `3d`, `2d` and `split` are the reader's override. The 3D code is a separate chunk loaded only when the stage shows it. The 2D board is the accessible alternative to the 3D view and stays available when WebGL is not.
 * The caption is a polite live region, so a screen reader hears what happens at each contact without the stage stealing focus.
 *
 * @see ./🧊️host/🟦️.tsx — the 3D canvas
 * @see ./🖼️board2d/🟦️.tsx — the 2D board
 * @see https://www.w3.org/WAI/ARIA/apg/patterns/radio/ — the segmented view choice
 */
import { lazy, Suspense, useCallback, useEffect, useMemo, useRef, useState, type ReactElement, type ReactNode } from "react";
import { useMediaQuery } from "@semio-tech/ui-react/chrome";
import { RIGS, sampleTimeline, type Timeline } from "../../🔌️library/🎞️timeline/🟦️.ts";
import type { NetHeight } from "../../🔌️library/🟦️.ts";
import { stage3dAvailable } from "../../🔌️library/🧊️stage/🟦️.ts";
import { Notice, Segmented, cn } from "../../🪟️chrome/🟦️.tsx";
import { useSite } from "../../🧭️context/🟦️.tsx";
import type { Layout, ViewId } from "../../💾️persistence/🟦️.ts";
import { Board2D } from "./🖼️board2d/🟦️.tsx";

const Stage3DHost = lazy(() => import("./🧊️host/🟦️.tsx").then((module) => ({ default: module.Stage3DHost })));

const VIEW_ICONS = { "first-person": "eye", "third-person": "user", top: "layout-grid", side: "arrow-right-left", "end-line": "move", broadcast: "camera", orbit: "scene-3d" } as const;

/** 🪝️ The width of an element, observed. */
function useWidth(): [React.RefObject<HTMLDivElement | null>, number] {
  const ref = useRef<HTMLDivElement>(null);
  const [width, setWidth] = useState(0);
  useEffect(() => {
    const element = ref.current;
    if (element === null) return;
    const observer = new ResizeObserver(() => setWidth(element.getBoundingClientRect().width));
    observer.observe(element);
    setWidth(element.getBoundingClientRect().width);
    return () => observer.disconnect();
  }, []);
  return [ref, width];
}

/** 🎥️ The view switcher: a segmented choice of the seven views, each with its shortcut digit. */
export function ViewSwitcher(props: { readonly view: ViewId; readonly onChange: (view: ViewId) => void; readonly compact?: boolean }): ReactElement {
  const { t } = useSite();
  return (
    <Segmented
      hideLabel
      label={t("view.label")}
      value={props.view}
      onChange={props.onChange}
      options={RIGS.map((rig, index) => ({ value: rig, icon: VIEW_ICONS[rig], label: props.compact ? <span className="font-mono text-[0.7rem]">{index + 1}</span> : <><span className="font-mono text-[0.65rem] text-muted-foreground">{index + 1}</span><span className="hidden lg:inline">{t(`view.${rig}`)}</span></>, title: `${t(`view.${rig}`)} (${index + 1})`, name: `${t(`view.${rig}`)} (${index + 1})` }))}
      className="max-w-full"
      data={{ "data-volleyball-views": "" }}
    />
  );
}

/** 🎬️ The stage of a timeline at `timeS`. `overlay` is drawn over the 3D view (landscape phones); `header` sits above the picture. */
export function Stage(props: { readonly timeline: Timeline; readonly net: NetHeight; readonly timeS: number; readonly view: ViewId; readonly onView: (view: ViewId) => void; readonly layout: Layout; readonly selectedId: string | null; readonly title: string; readonly description: string; readonly caption?: string; readonly overlay?: ReactNode; readonly header?: ReactNode; readonly fill?: boolean }): ReactElement {
  const { t, reducedMotion, preferences } = useSite();
  const systemContrast = useMediaQuery("(prefers-contrast: more)");
  const look = useMemo(() => ({ environment: true, highContrast: preferences.contrast === "high" || systemContrast, trail: preferences.ballTrail }), [preferences.contrast, systemContrast, preferences.ballTrail]);
  const [ref, width] = useWidth();
  const [fallback, setFallback] = useState(false);
  const [ready3d, setReady3d] = useState(false);
  const onPhase = useCallback((kind: string): void => setReady3d(kind === "ready"), []);
  const unavailable = !stage3dAvailable(props.timeline.discipline);
  useEffect(() => setFallback(false), [props.layout]);
  const snapshot = useMemo(() => sampleTimeline(props.timeline, props.timeS, { selectedId: props.selectedId, trailCount: preferences.ballTrail ? 14 : 0, trailStepS: 1 / 20 }), [props.timeline, props.timeS, props.selectedId, preferences.ballTrail]);
  const resolved: "3d" | "2d" | "split" = fallback || unavailable ? "2d" : props.layout === "auto" ? (width >= 980 ? "split" : "3d") : props.layout;
  const show3d = resolved !== "2d";
  const show2d = resolved !== "3d";
  return (
    <div ref={ref} data-volleyball-stage="" data-layout={resolved} className="flex h-full min-h-0 w-full flex-col">
      {props.header}
      <div className={cn("relative grid min-h-0 flex-1", resolved === "split" ? "grid-cols-[minmax(0,3fr)_minmax(0,2fr)]" : "grid-cols-1")}>
        {show3d ? (
          <div className="relative min-h-0 min-w-0">
            {resolved === "3d" && !ready3d ? <div className="absolute inset-0 bg-muted/30 p-single"><Board2D snapshot={snapshot} title={props.title} description={props.description} /></div> : null}
            <Suspense fallback={<Notice kind="loading" title={t("stage.loading")} className="m-double" />}>
              <Stage3DHost snapshot={snapshot} discipline={props.timeline.discipline} net={props.net} look={look} rig={props.view} description={props.description} active={show3d} onDrag={() => props.view !== "orbit" && props.onView("orbit")} onFallback={() => setFallback(true)} onPhase={onPhase} />
            </Suspense>
          </div>
        ) : null}
        {show2d ? <div className="relative min-h-0 min-w-0 bg-muted/30 p-single"><Board2D snapshot={snapshot} title={props.title} description={props.description} /></div> : null}
        {props.overlay}
      </div>
      <p role="status" aria-live="polite" aria-atomic="true" data-volleyball-caption="" className={cn("m-0 min-h-6 px-double py-single text-xs", props.caption === undefined && "sr-only")}>{props.caption}</p>
    </div>
  );
}
