import type { World3dToolPickRequest } from "../../🔭️scene-schema/🟦️.ts";
/** 🪝️ Binds tool picking to one world window: it owns the pointer while the scene asks for operands, outlines what a click
 * would take and what the tool already holds, and announces a refused click. A mouse picks on the press; a finger picks when
 * it lifts where it landed, so a long press, a second finger or a drag to orbit picks nothing. The pick is sent as `worldToolPick`, never as
 * a selection, so the user's selection and picking granularity stay as they were. */
import { useCallback, useEffect, useMemo, useRef, useState, type MutableRefObject } from "../../../⚛️react-port/🟦️.ts";
import { Vector3, type ThreeCamera } from "@semio-tech/ui-react";
import { world3dComponentInteractionTarget, world3dLeftReleaseIsDrag } from "../../🔗️instance-selection/🟦️.ts";
import { paneSuffixFromSurfaceId } from "../../🎯️marquee-and-bridges/🟦️.tsx";
import type { WorldEngagementPreviewItem, WorldInstanceRecord, WorldMeshRecord } from "../../🔭️scene-schema/🟦️.ts";
import { world3dToolPickMessage, world3dToolPickOutline, world3dToolPickResolve, type World3dToolPickResult } from "../🟦️.ts";

type PointerLike = { readonly button?: number; readonly clientX: number; readonly clientY: number; readonly pointerType?: string; readonly type?: string };
type Highlight = { readonly objectId: string; readonly element: "object" | "vertex" | "edge" | "face"; readonly index?: number };

const PICK_ELEMENTS = ["vertex", "edge", "face"] as const;

export function useWorld3dToolPick({ request, instances, meshes, cameraRef, hostRef, dispatch, surfaceId, locale }: {
  readonly request: World3dToolPickRequest | undefined;
  readonly instances: readonly WorldInstanceRecord[];
  readonly meshes: readonly WorldMeshRecord[];
  readonly cameraRef: MutableRefObject<ThreeCamera | null>;
  readonly hostRef: MutableRefObject<HTMLDivElement | null>;
  readonly dispatch: (action: string, args: Record<string, unknown>) => void;
  readonly surfaceId: string | undefined;
  readonly locale: string;
}) {
  const [hover, setHover] = useState<Highlight | null>(null);
  const [refusal, setRefusal] = useState("");
  const held = useRef<PointerLike | null>(null);
  const accepted = request?.accept.join(" ");
  useEffect(() => {
    held.current = null;
    setHover(null);
    setRefusal("");
  }, [accepted]);

  const resolve = useCallback((event: PointerLike): World3dToolPickResult => {
    const host = hostRef.current, camera = cameraRef.current;
    if (!request || !host || !camera) return { type: "none" };
    const rect = host.getBoundingClientRect();
    return world3dToolPickResolve(instances, meshes, [event.clientX - rect.left, event.clientY - rect.top], request.accept, point => {
      const projected = new Vector3(point[0], point[1], point[2]).project(camera);
      if (projected.z < -1 || projected.z > 1) return null;
      return { x: ((projected.x + 1) / 2) * rect.width, y: ((1 - projected.y) / 2) * rect.height, depth: projected.z };
    });
  }, [cameraRef, hostRef, instances, meshes, request]);

  const take = useCallback((result: World3dToolPickResult): void => {
    if (!request || result.type === "none") return;
    if (result.type === "refused") {
      setRefusal(world3dToolPickMessage(result.kind, request.accept, locale));
      return;
    }
    const instance = instances.find(entry => entry.id === result.objectId);
    const id = result.element === "object" ? instance?.interactionId ?? result.objectId : world3dComponentInteractionTarget(instances, meshes, result.objectId, result.element, result.index!)?.id;
    if (id === undefined) return;
    setRefusal("");
    dispatch("worldToolPick", { pane: paneSuffixFromSurfaceId(surfaceId), id, granularity: result.element, position: [...result.point] });
  }, [dispatch, instances, locale, meshes, request, surfaceId]);

  const down = useCallback((event: PointerLike): boolean => {
    held.current = null;
    if (!request || event.button !== 0) return false;
    const result = resolve(event);
    if (result.type === "none") return false;
    if (event.pointerType === "touch") held.current = { clientX: event.clientX, clientY: event.clientY };
    else take(result);
    return true;
  }, [request, resolve, take]);

  const travelled = (landed: PointerLike, event: PointerLike): boolean => world3dLeftReleaseIsDrag(landed.clientX, landed.clientY, event.clientX, event.clientY);

  const move = useCallback((event: PointerLike): void => {
    if (held.current && travelled(held.current, event)) held.current = null;
    if (!request) return;
    const result = resolve(event);
    const next = result.type === "pick" ? { objectId: result.objectId, element: result.element, index: result.index } : null;
    setHover(previous => previous?.objectId === next?.objectId && previous?.element === next?.element && previous?.index === next?.index ? previous : next);
  }, [request, resolve]);

  const up = useCallback((event: PointerLike): void => {
    const landed = held.current;
    held.current = null;
    if (landed && event.type !== "pointercancel" && !travelled(landed, event)) take(resolve(landed));
  }, [resolve, take]);

  const cancel = useCallback((): void => {
    held.current = null;
  }, []);

  const leave = useCallback(() => setHover(null), []);

  const hovered = useMemo<readonly WorldEngagementPreviewItem[]>(
    () => request && hover ? world3dToolPickOutline(instances, meshes, hover.objectId, hover.element, hover.index).map(item => ({ ...item, tone: "warning" as const })) : [],
    [hover, instances, meshes, request],
  );

  const picked = useMemo<readonly WorldEngagementPreviewItem[]>(() => {
    const ids = new Set(request?.picked ?? []);
    if (ids.size === 0) return [];
    return instances.flatMap(instance => {
      const key = instance.interactionId ?? instance.id;
      if (ids.has(key)) return world3dToolPickOutline(instances, meshes, instance.id, "object");
      return [...ids].flatMap(id => PICK_ELEMENTS.flatMap(element => {
        const stem = `${key}.${element}.`;
        if (!id.startsWith(stem)) return [];
        const mesh = meshes.find(entry => entry.id === (instance.meshId ?? instance.id))?.data;
        const indices = new Set(element === "face" ? mesh?.faceIds : element === "edge" ? mesh?.edgeIds : mesh?.vertexIds);
        const index = [...indices].find(candidate => world3dComponentInteractionTarget(instances, meshes, instance.id, element, candidate)?.id === id);
        return index === undefined ? [] : world3dToolPickOutline(instances, meshes, instance.id, element, index);
      }));
    });
  }, [instances, meshes, request?.picked]);

  return { down, move, up, cancel, leave, hovered, picked, refusal };
}
