/** 🎞️ The rig of a world surface (`rigJson`): animation, skins, morph targets, the file's lights and cameras, played at
 * display rate on the drawn scene, with its playback bar. Nothing starts by itself and nothing draws while paused.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | World3dHost}.
 */
import { editorCanvasOwnsKey } from "../../⌨️editor-input/🟦️.ts";
import { useEffect, useId, useMemo, useState, type RefObject } from "../../⚛️react-port/🟦️.ts";
import { Bone, BufferGeometry, DirectionalLight, Matrix4, PointLight, Skeleton, SkinnedMesh, SpotLight, type Group } from "@semio-tech/ui-react";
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
  readonly locale: string | undefined;
}) {
  const id = useId();
  const reading = useMemo(() => readRigLane(rigJson), [rigJson]);
  const lane = reading.lane;
  const [store] = useState(createRigTransportStore);
  const language = locale ?? (typeof document !== "undefined" ? document.documentElement.lang : "");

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

  if (!lane) return reading.problems.length ? <p role="status" data-slot="rig-fault" tabIndex={0} style={{ bottom: "var(--window-frame-bottom-clearance, 0px)" }} className="absolute inset-x-0 z-30 m-0 max-h-[50%] overflow-y-auto overscroll-contain border-t bg-background px-single py-1 text-sm text-foreground [overflow-wrap:anywhere]">{rigProblemMessage(reading.problems[0]!.code, language)}</p> : null;
  if (!drawable || (lane.clips.length === 0 && lane.cameras.length === 0)) return null;
  return <RigTransportBar id={id} store={store} clips={lane.clips} cameras={lane.cameras} locale={language} />;
}
