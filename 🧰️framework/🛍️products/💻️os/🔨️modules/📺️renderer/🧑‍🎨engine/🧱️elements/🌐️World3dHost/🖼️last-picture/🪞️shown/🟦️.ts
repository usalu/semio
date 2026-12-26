/** 🪞️ What the mounted 3D windows show, for the last picture to take, and the handover of a camera from the picture to the window that replaces it. */
import { createContext, useContext, useEffect, useRef, type RefObject } from "../../../⚛️react-port/🟦️.ts";
import { type World3dScene } from "@semio-tech/framework";
import { useFrame, useThree } from "../../🎨️mesh-render/🟦️.tsx";
import { KeptViewDocumentContext } from "../../../💾️kept-view/🟦️.ts";
import { type WorldParsedCameraState } from "../../🔭️scene-schema/🟦️.ts";

export type ShownWorld3dV1 = Readonly<{ windowId: string; surfaceId: string; controllerId: string; documentId: string | null; scene: World3dScene; camera: WorldParsedCameraState; element: HTMLElement | null; drawn: boolean }>;

export function createShownWorld3dV1() {
  const windows = new Set<() => ShownWorld3dV1 | null>();
  const listeners = new Set<() => void>();
  let revision = 0;
  const touch = (): void => {
    revision += 1;
    for (const listener of [...listeners]) listener();
  };
  return {
    touch,
    revision: (): number => revision,
    all: (): readonly ShownWorld3dV1[] => [...windows].flatMap((read) => read() ?? []),
    show: (read: () => ShownWorld3dV1 | null): (() => void) => {
      windows.add(read);
      touch();
      return () => {
        windows.delete(read);
        touch();
      };
    },
    subscribe: (listener: () => void): (() => void) => {
      listeners.add(listener);
      return () => void listeners.delete(listener);
    },
  };
}

export const world3dShownV1 = createShownWorld3dV1();
export const world3dPicturedV1 = createShownWorld3dV1();

/** 🖼️ `true` inside the windows of a last picture, which are never taken as a new one. */
export const World3dPictureContext = createContext(false);

const adopters = new Map<string, Set<(camera: WorldParsedCameraState) => void>>();

/** 🤝️ Gives the camera the person moved in the picture to the window now drawn in its place. */
export function handWorld3dCameraV1(windowId: string, camera: WorldParsedCameraState): void {
  for (const adopt of [...(adopters.get(windowId) ?? [])]) adopt(camera);
}

export function adoptWorld3dCameraV1(windowId: string, adopt: (camera: WorldParsedCameraState) => void): () => void {
  let held = adopters.get(windowId);
  if (!held) adopters.set(windowId, (held = new Set()));
  held.add(adopt);
  return () => {
    held.delete(adopt);
    if (held.size === 0) adopters.delete(windowId);
  };
}

const PAINTED_FRAMES = 3;

/** 🎞️ Sits inside a window's canvas and says once, for each set of instances, that frames of it have been drawn: before that the canvas is still blank.
 * A canvas that draws only on demand may draw a change once, so it asks for the few frames it counts and no more. */
export function World3dPaintedProbe({ of, onPainted }: { readonly of: object; readonly onPainted: (of: object) => void }): null {
  const counted = useRef<Readonly<{ of: object; frames: number }>>({ of, frames: 0 });
  const invalidate = useThree((state) => state.invalidate);
  useEffect(() => invalidate(), [of, invalidate]);
  useFrame(() => {
    if (counted.current.of !== of) counted.current = { of, frames: 0 };
    if (counted.current.frames >= PAINTED_FRAMES) return;
    counted.current = { of, frames: counted.current.frames + 1 };
    if (counted.current.frames === PAINTED_FRAMES) onPainted(of);
    else invalidate();
  });
  return null;
}

export type ShownWorld3dInput = Readonly<{ windowId: string | null; surfaceId: string; controllerId: string; scene: World3dScene | undefined; camera: WorldParsedCameraState; hostRef: RefObject<HTMLElement | null>; drawn: () => boolean; adopt: (camera: WorldParsedCameraState) => void }>;

/** 📣️ Reports one mounted window while it has a scene. */
export function useShownWorld3dV1(input: ShownWorld3dInput): void {
  const documentId = useContext(KeptViewDocumentContext);
  const pictured = useContext(World3dPictureContext);
  const registry = pictured ? world3dPicturedV1 : world3dShownV1;
  const latest = useRef({ ...input, documentId });
  latest.current = { ...input, documentId };
  const { windowId, scene } = input;
  useEffect(
    () =>
      windowId === null
        ? undefined
        : registry.show(() => {
            const { scene: held, camera, hostRef, surfaceId, controllerId, documentId: of, drawn } = latest.current;
            return held ? { windowId, surfaceId, controllerId, documentId: of, scene: held, camera, element: hostRef.current, drawn: drawn() } : null;
          }),
    [registry, windowId],
  );
  useEffect(() => registry.touch(), [registry, scene?.meshesJson, scene?.instancesJson, scene?.meshContent, scene?.environmentJson, scene?.referencesJson, scene?.drawingPlanesJson, scene?.targetVolumesJson, scene?.pointsJson, scene?.annotations, scene?.modellingOptions]);
  useEffect(() => (windowId === null || pictured ? undefined : adoptWorld3dCameraV1(windowId, (camera) => latest.current.adopt(camera))), [windowId, pictured]);
}
