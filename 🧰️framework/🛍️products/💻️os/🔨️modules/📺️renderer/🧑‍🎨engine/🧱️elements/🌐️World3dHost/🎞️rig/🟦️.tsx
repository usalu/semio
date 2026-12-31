/** 🎞️ The rig of a world surface (`rigJson`): animation, skins, morph targets, the file's lights and cameras, played at
 * display rate on the drawn scene, with its playback bar. Nothing starts by itself and nothing draws while paused.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | World3dHost}.
 */
import { surfaceControlProps } from "../../🛠️ShellHelpers/🎛️surface-controls/🟦️.ts";
import { editorCanvasOwnsKey } from "../../⌨️editor-input/🟦️.ts";
import { useEffect, useId, useRef, useState, type RefObject } from "../../⚛️react-port/🟦️.ts";
import { SharedBorderRow, Bone, BufferGeometry, DirectionalLight, Matrix4, PointLight, Skeleton, SkinnedMesh, SpotLight, type Group } from "@semio-tech/ui-react";
import { rigProblemMessage, type RigLane, type RigReading } from "./🧬️lane/🟦️.ts";
import { createRigTransportStore } from "./⏯️transport/🟦️.ts";
import { createRigStage, rigAwaitsStage, type RigStage, type RigView } from "./🎭️stage/🟦️.ts";
import { RigTransportBar } from "./🎛️transport-bar/🟦️.tsx";
import { reconcileRigCamera } from "./📷️view/🟦️.ts";

const KIT = { Bone, BufferGeometry, DirectionalLight, Matrix4, PointLight, Skeleton, SkinnedMesh, SpotLight };

type Rooted = Group & { readonly __r3f?: { readonly root: { getState: () => RigView } } };

type WorldRigProps = {
  /** 🖥️ Whether this page can draw at all; without it no stage is waited for. */
  readonly drawable: boolean;
  readonly reading: RigReading;
  readonly keyBound: (event: KeyboardEvent) => boolean;
  readonly hostRef: RefObject<HTMLDivElement | null>;
  readonly groupRef: RefObject<Group | null>;
  readonly locale: string;
};

export function WorldRig({ owner, ...props }: WorldRigProps & { readonly owner?: string }) {
  return <RigPlayback key={owner} {...props} />;
}

function RigPlayback({ keyBound, drawable, reading, hostRef, groupRef, locale }: WorldRigProps) {
  const id = useId();
  const lane = reading.lane;
  const [store] = useState(createRigTransportStore);
  const [skinProblem, setSkinProblem] = useState<"skin" | "skin-limit" | null>(null);
  const previousLane = useRef<RigLane | null>(null);
  const refreshStage = useRef<(() => void) | null>(null);
  const needsStage = rigAwaitsStage(lane, drawable);

  useEffect(() => {
    const camera = store.get().camera;
    const reconciled = reconcileRigCamera(previousLane.current, lane, camera);
    previousLane.current = lane;
    store.send({ type: "clips", clips: lane?.clips ?? [] });
    if (reconciled !== camera) store.send({ type: "camera", camera: reconciled });
    refreshStage.current?.();
  }, [lane, store]);

  useEffect(() => {
    if (!needsStage) return;
    let stage: RigStage | null = null;
    let notice = 0;
    let waiting = 0;
    let ticking = 0;
    let last = 0;
    const publishLimit = (problem: "skin" | "skin-limit" | null) => {
      const revision = ++notice;
      queueMicrotask(() => { if (revision === notice) setSkinProblem(problem); });
    };
    const attach = () => {
      waiting = 0;
      const current = previousLane.current;
      if (!current) return;
      const group = groupRef.current as Rooted | null;
      if (group?.__r3f && stage?.group === group && stage.update(current)) {
        group.__r3f.root.getState().invalidate();
        return;
      }
      if (stage) {
        publishLimit(null);
        stage.release();
        stage = null;
      }
      if (!group?.__r3f) {
        waiting = requestAnimationFrame(attach);
        return;
      }
      stage = createRigStage(KIT, current, store.get, () => group.__r3f!.root.getState(), group, publishLimit);
    };
    const tick = (now: number) => {
      store.send({ type: "advance", seconds: (now - last) / 1000 });
      last = now;
      ticking = store.get().playing ? requestAnimationFrame(tick) : 0;
    };
    const follow = () => {
      if (!waiting) attach();
      if (!store.get().playing || ticking) return;
      last = performance.now();
      ticking = requestAnimationFrame(tick);
    };
    publishLimit(null);
    refreshStage.current = follow;
    const unsubscribe = store.subscribe(follow);
    follow();
    return () => {
      notice += 1;
      refreshStage.current = null;
      unsubscribe();
      cancelAnimationFrame(waiting);
      cancelAnimationFrame(ticking);
      stage?.release();
    };
  }, [groupRef, needsStage, store]);

  useEffect(() => {
    const host = hostRef.current;
    if (!host || !lane || !drawable) return;
    const onKey = (event: KeyboardEvent) => {
      if (event.defaultPrevented || event.shiftKey || event.ctrlKey || event.metaKey || event.altKey || event.repeat || !editorCanvasOwnsKey(host, event) || keyBound(event)) return;
      if (store.get().camera !== null && (event.key === "f" || event.key === "F")) {
        event.preventDefault();
        event.stopPropagation();
        return store.send({ type: "camera", camera: null });
      }
      if (event.code !== "Space" || store.get().clip === null) return;
      event.preventDefault();
      event.stopPropagation();
      store.send({ type: "toggle" });
    };
    host.addEventListener("keydown", onKey);
    return () => host.removeEventListener("keydown", onKey);
  }, [drawable, hostRef, keyBound, lane, store]);

  if (!lane) return reading.problems.length ? (
    <SharedBorderRow orientation="vertical" role="status" data-slot="rig-fault" {...surfaceControlProps} className="pointer-events-auto z-30 min-h-0 shrink-0 bg-background text-sm text-foreground">
      <p tabIndex={0} data-shared-border-cell="" className="m-0 min-h-0 overflow-y-auto overscroll-contain px-single py-1 [overflow-wrap:anywhere]">{rigProblemMessage(reading.problems[0]!.code, locale)}</p>
    </SharedBorderRow>
  ) : null;
  if (!drawable) return null;
  return <>
    {needsStage && skinProblem ? (
      <SharedBorderRow orientation="vertical" role="status" data-slot="rig-skin-limit" {...surfaceControlProps} className="pointer-events-auto z-30 min-h-0 shrink-0 bg-background text-sm text-foreground">
        <p data-shared-border-cell="" className="m-0 px-single py-1 [overflow-wrap:anywhere]">{rigProblemMessage(skinProblem, locale)}</p>
      </SharedBorderRow>
    ) : null}
    {lane.clips.length || lane.cameras.length ? <RigTransportBar id={id} store={store} clips={lane.clips} cameras={lane.cameras} locale={locale} /> : null}
  </>;
}
