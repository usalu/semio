/** 🎞️ The rig of a world surface (`rigJson`): animation, skins, morph targets, the file's lights and cameras, played at
 * display rate on the drawn scene, with its playback bar. Nothing starts by itself and nothing draws while paused.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | World3dHost}.
 */
import { surfaceControlProps } from "../../🛠️ShellHelpers/🎛️surface-controls/🟦️.ts";
import { editorCanvasOwnsKey } from "../../⌨️editor-input/🟦️.ts";
import { useEffect, useId, useMemo, useState, type RefObject } from "../../⚛️react-port/🟦️.ts";
import { SharedBorderRow, Bone, BufferGeometry, DirectionalLight, Matrix4, PointLight, Skeleton, SkinnedMesh, SpotLight, type Group } from "@semio-tech/ui-react";
import { readRigLane, rigProblemMessage } from "./🧬️lane/🟦️.ts";
import { createRigTransportStore } from "./⏯️transport/🟦️.ts";
import { createRigStage, rigAwaitsStage, type RigStage, type RigView } from "./🎭️stage/🟦️.ts";
import { RigTransportBar } from "./🎛️transport-bar/🟦️.tsx";

const KIT = { Bone, BufferGeometry, DirectionalLight, Matrix4, PointLight, Skeleton, SkinnedMesh, SpotLight };

type Rooted = Group & { readonly __r3f?: { readonly root: { getState: () => RigView } } };

export function WorldRig({ keyBound, drawable, rigJson, hostRef, groupRef, locale }: {
  /** 🖥️ Whether this page can draw at all; without it no stage is waited for. */
  readonly drawable: boolean;
  readonly rigJson: string | undefined;
  readonly keyBound: (event: KeyboardEvent) => boolean;
  readonly hostRef: RefObject<HTMLDivElement | null>;
  readonly groupRef: RefObject<Group | null>;
  readonly locale: string;
}) {
  const id = useId();
  const reading = useMemo(() => readRigLane(rigJson), [rigJson]);
  const lane = reading.lane;
  const [store] = useState(createRigTransportStore);

  useEffect(() => {
    store.send({ type: "clips", clips: lane?.clips ?? [] });
    if (!lane?.cameras.some((camera) => camera.id === store.get().camera)) store.send({ type: "camera", camera: null });
  }, [lane, store]);

  useEffect(() => {
    if (!rigAwaitsStage(lane, drawable)) return;
    let stage: RigStage | null = null;
    let waiting = 0;
    let ticking = 0;
    let last = 0;
    const attach = () => {
      waiting = 0;
      const group = groupRef.current as Rooted | null;
      if (stage && stage.group === group) return group!.__r3f!.root.getState().invalidate();
      stage?.release();
      stage = null;
      if (!group?.__r3f) {
        waiting = requestAnimationFrame(attach);
        return;
      }
      stage = createRigStage(KIT, lane, store.get, () => group.__r3f!.root.getState(), group);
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
    const unsubscribe = store.subscribe(follow);
    follow();
    return () => {
      unsubscribe();
      cancelAnimationFrame(waiting);
      cancelAnimationFrame(ticking);
      stage?.release();
    };
  }, [drawable, groupRef, lane, store]);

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
    <SharedBorderRow orientation="vertical" role="status" data-slot="rig-fault" {...surfaceControlProps} className="pointer-events-auto z-30 min-h-0 max-h-[50%] shrink-0 bg-background text-sm text-foreground">
      <p tabIndex={0} data-shared-border-cell="" className="m-0 min-h-0 overflow-y-auto overscroll-contain px-single py-1 [overflow-wrap:anywhere]">{rigProblemMessage(reading.problems[0]!.code, locale)}</p>
    </SharedBorderRow>
  ) : null;
  if (!drawable || (lane.clips.length === 0 && lane.cameras.length === 0)) return null;
  return <RigTransportBar id={id} store={store} clips={lane.clips} cameras={lane.cameras} locale={locale} />;
}
