/** 🧊️ The 3D stage host: a canvas that loads the renderer lazily with a progress bar and a cancel button, draws the latest snapshot, honours the camera view, orbits by pointer, wheel, pinch and keyboard, caps the pixel ratio at 2 and stops drawing while it is off screen or the page is hidden.
 * A failure (no renderer, no WebGL, cancelled) never breaks the page: the host says what happened and offers the 2D board, which shows the same snapshot as accessible text and graphics.
 *
 * @see ../../../🔌️library/🧊️stage/🟦️.ts — the stage interface
 */
import { useEffect, useRef, useState, type ReactElement } from "react";
import { createStage3D, stage3dAvailable, type Stage3D, type StageLook } from "../../../🔌️library/🧊️stage/🟦️.ts";
import type { RigKind, Snapshot } from "../../../🔌️library/🎞️timeline/🟦️.ts";
import type { Discipline, NetHeight } from "../../../🔌️library/🟦️.ts";
import { Button, Notice, ProgressNotice, cn } from "../../../🪟️chrome/🟦️.tsx";
import { useSite } from "../../../🧭️context/🟦️.tsx";

export type Phase = { readonly kind: "loading"; readonly fraction: number; readonly label: string } | { readonly kind: "ready" } | { readonly kind: "failed"; readonly cancelled: boolean };

/** 🧊️ The 3D stage of a snapshot. `onFallback` asks the page to show the 2D board instead. */
export function Stage3DHost(props: { readonly snapshot: Snapshot; readonly discipline: Discipline; readonly net: NetHeight; readonly look: StageLook; readonly rig: RigKind; readonly description: string; readonly onDrag: () => void; readonly onFallback: () => void; readonly onPhase: (kind: Phase["kind"]) => void; readonly active: boolean }): ReactElement {
  const { t, reducedMotion } = useSite();
  const { snapshot, discipline, rig, net } = props;
  const canvas = useRef<HTMLCanvasElement>(null);
  const stage = useRef<Stage3D | null>(null);
  const latest = useRef({ snapshot, rig, look: props.look });
  const [phase, setPhase] = useState<Phase>({ kind: "loading", fraction: 0, label: "" });
  const [attempt, setAttempt] = useState(0);
  const { onPhase } = props;
  useEffect(() => onPhase(phase.kind), [phase.kind, onPhase]);
  const controller = useRef<AbortController | null>(null);
  latest.current = { snapshot, rig, look: props.look };
  useEffect(() => {
    if (!props.active) return;
    const element = canvas.current;
    if (element === null) return;
    if (!stage3dAvailable(discipline)) {
      setPhase({ kind: "failed", cancelled: false });
      return;
    }
    const abort = new AbortController();
    controller.current = abort;
    setPhase({ kind: "loading", fraction: 0, label: "" });
    let disposed = false;
    let running: Stage3D | null = null;
    createStage3D(element, { discipline, net, reducedMotion, rig: latest.current.rig, look: latest.current.look, signal: abort.signal, onProgress: (fraction, label) => !disposed && setPhase({ kind: "loading", fraction, label }) }).then(
      (created) => {
        if (disposed) return created.dispose();
        running = created;
        stage.current = created;
        setPhase({ kind: "ready" });
      },
      () => !disposed && setPhase({ kind: "failed", cancelled: abort.signal.aborted }),
    );
    return () => {
      disposed = true;
      abort.abort();
      running?.dispose();
      stage.current = null;
    };
  }, [discipline, net, reducedMotion, attempt, props.active]);
  useEffect(() => {
    stage.current?.setLook(props.look);
  }, [props.look.environment, props.look.highContrast, props.look.trail, phase.kind]);
  useEffect(() => {
    stage.current?.setRig(rig);
  }, [rig, phase.kind]);
  useEffect(() => {
    if (phase.kind === "ready") stage.current?.setSnapshot(snapshot);
  }, [snapshot, phase.kind]);
  const origin = useRef<{ x: number; y: number } | null>(null);
  const onPointerDown = (event: React.PointerEvent<HTMLCanvasElement>): void => void (origin.current = { x: event.clientX, y: event.clientY });
  const onPointerMove = (event: React.PointerEvent<HTMLCanvasElement>): void => {
    if (origin.current !== null && Math.hypot(event.clientX - origin.current.x, event.clientY - origin.current.y) > 6) {
      origin.current = null;
      props.onDrag();
    }
  };
  const onPointerEnd = (): void => void (origin.current = null);
  return (
    <div data-volleyball-stage3d="" className={cn("relative h-full min-h-0 w-full overflow-hidden", phase.kind === "ready" && "bg-muted/40")}>
      <canvas
        ref={canvas}
        tabIndex={phase.kind === "ready" ? 0 : -1}
        role="img"
        aria-label={t("stage.canvasLabel")}
        aria-description={props.description}
        aria-keyshortcuts="ArrowLeft ArrowRight ArrowUp ArrowDown + -"
        className="block h-full w-full touch-none outline-none focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-[-2px]"
        onPointerDown={onPointerDown}
        onPointerMove={onPointerMove}
        onPointerUp={onPointerEnd}
        onPointerCancel={onPointerEnd}
        onWheel={() => props.onDrag()}
        onKeyDown={(event) => ["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown", "+", "-"].includes(event.key) && props.onDrag()}
      />
      {phase.kind === "loading" ? (
        <div className="absolute inset-x-0 bottom-0 p-double">
          <ProgressNotice label={phase.label === "" ? t("stage.loading") : t("stage.loadingLabel", { label: ["renderer", "model", "tessellate", "scene"].includes(phase.label) ? t(`stage.step.${phase.label}`) : t("stage.step.clip", { clip: phase.label }) })} done={Math.round(phase.fraction * 100)} total={100} cancelLabel={t("action.cancel")} onCancel={() => controller.current?.abort()} className="bg-background/90" />
        </div>
      ) : null}
      {phase.kind === "failed" ? (
        <div className="absolute inset-0 grid place-items-center p-double">
          <Notice kind={phase.cancelled ? "info" : "unavailable"} title={phase.cancelled ? t("stage.cancelled") : t("stage.unavailable")} className="max-w-md bg-background/95" actions={<><Button variant="primary" icon="layout-grid" onClick={props.onFallback}>{t("stage.use2d")}</Button><Button icon="rotate-ccw" onClick={() => setAttempt(attempt + 1)}>{t("action.retry")}</Button></>}>{phase.cancelled ? t("stage.cancelledBody") : t("stage.unavailableBody")}</Notice>
        </div>
      ) : null}
    </div>
  );
}
