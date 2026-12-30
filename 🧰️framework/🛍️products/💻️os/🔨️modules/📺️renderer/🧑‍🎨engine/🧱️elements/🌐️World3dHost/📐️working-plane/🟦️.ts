/** 📐️ The working plane of an armed tool: the guest states it in the scene's selection lane, the host intersects the pointer ray with it.
 * @see ../🧬️schema/🧭️engagement/🔣️.json */
import { localizedLabelTextV1 } from "../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";
import { Ray as ThreeRay, Vector3, type Camera as ThreeCamera } from "three";
import { contextPickV1 } from "../../🗣️Interpreter/🖱️surface-menu/🟦️.ts";
import { world3dInstanceInteractionTarget, world3dMarkerInteractionTarget, worldVortexHitProxy } from "../🔗️instance-selection/🟦️.ts";
import type { WorldVortexRecord } from "../🔭️scene-schema/🟦️.ts";
import type { World3dSection } from "@semio-tech/framework";
import { resolveClickInstanceId, worldRayFromNdc } from "../🎯️marquee-and-bridges/🟦️.tsx";

export type World3dVector = readonly [number, number, number];
export type World3dWorkingPlane = { readonly origin: World3dVector; readonly xAxis: World3dVector; readonly yAxis: World3dVector };
export type World3dPlanePick = { readonly position: [number, number, number]; readonly unitsPerPixel: number };

/** 🌍️ The plane of a scene that states none: the world ground z=0. */
export const WORLD3D_GROUND_PLANE: World3dWorkingPlane = { origin: [0, 0, 0], xAxis: [1, 0, 0], yAxis: [0, 1, 0] };

/** 🚫️ The smallest |cosine| between pointer ray and plane normal that still yields a point; a flatter ray would land far away. */
export const WORLD3D_PLANE_MIN_INCIDENCE = 0.02;

type Ray = { origin: Vector3; direction: Vector3 };

function rayAt(x: number, y: number, rect: DOMRect, camera: ThreeCamera): Ray | null {
  return worldRayFromNdc(((x - rect.left) / rect.width) * 2 - 1, 1 - ((y - rect.top) / rect.height) * 2, camera);
}

/** 🔦️ The pointer ray as plain triples for an engagement message; nothing when the camera yields none. */
export function world3dPointerRay(clientX: number, clientY: number, rect: DOMRect, camera: ThreeCamera): { readonly rayOrigin: [number, number, number]; readonly rayDirection: [number, number, number] } | null {
  const ray = rect.width > 0 && rect.height > 0 ? rayAt(clientX, clientY, rect, camera) : null;
  return ray ? { rayOrigin: [ray.origin.x, ray.origin.y, ray.origin.z], rayDirection: [ray.direction.x, ray.direction.y, ray.direction.z] } : null;
}

/** 🎯️ Where the pointer ray meets `plane`, with the world length one pixel covers there, so tolerances follow zoom. Null when the ray misses or grazes the plane. */
export function raycastWorkingPlane(clientX: number, clientY: number, rect: DOMRect, camera: ThreeCamera, plane: World3dWorkingPlane = WORLD3D_GROUND_PLANE): World3dPlanePick | null {
  if (rect.width <= 0 || rect.height <= 0) return null;
  const normal = new Vector3(...plane.xAxis).cross(new Vector3(...plane.yAxis)).normalize();
  if (normal.lengthSq() < 0.5) return null;
  const origin = new Vector3(...plane.origin);
  const meet = (x: number, y: number): Vector3 | null => {
    const ray = rayAt(x, y, rect, camera);
    if (!ray) return null;
    const incidence = ray.direction.dot(normal);
    if (Math.abs(incidence) < WORLD3D_PLANE_MIN_INCIDENCE) return null;
    const distance = origin.clone().sub(ray.origin).dot(normal) / incidence;
    return distance >= 0 ? ray.origin.addScaledVector(ray.direction, distance) : null;
  };
  const hit = meet(clientX, clientY);
  if (!hit) return null;
  const spans = [meet(clientX + 1, clientY), meet(clientX, clientY + 1)].flatMap((beside) => (beside ? [beside.distanceTo(hit)] : []));
  return spans.length ? { position: [hit.x, hit.y, hit.z], unitsPerPixel: Math.min(...spans) } : null;
}

type EngagementState = { readonly engagementSessionActive?: boolean; readonly engagementOnSelection?: boolean; readonly ids?: readonly string[] };
type Press = { readonly clientX: number; readonly clientY: number; readonly shiftKey: boolean; readonly ctrlKey: boolean; readonly metaKey: boolean; readonly altKey: boolean };

/** ✏️ Whether the armed tool owns every left press; under the select tool it owns only presses on the selection. */
export function world3dEngagedEverywhere(selection: EngagementState): boolean {
  return selection.engagementSessionActive === true && selection.engagementOnSelection !== true;
}

/** 👆️ Whether this left press belongs to the engaged tool, decided by the host's own pick so it needs no guest round trip. A part drawn as selected counts too: a selected whole, such as a zone, is grabbed by its walls. */
export function world3dPressEngages(press: Press, selection: EngagementState, instances: Parameters<typeof resolveClickInstanceId>[0], meshes: Parameters<typeof resolveClickInstanceId>[1], rect: DOMRect, camera: ThreeCamera, section?: World3dSection): boolean {
  if (world3dEngagedEverywhere(selection)) return !press.altKey;
  if (selection.engagementSessionActive !== true || press.shiftKey || press.ctrlKey || press.metaKey || press.altKey) return false;
  const hit = resolveClickInstanceId(instances, meshes, { x: press.clientX - rect.left, y: press.clientY - rect.top }, rect, camera, section);
  return hit !== null && hit !== undefined && ((selection.ids ?? []).includes(hit) || instances.some((instance) => instance.id === hit && instance.selected === true));
}

/** 🖌️ Whether a press lands on a drawn instance, where a paint-mode drag paints instead of orbiting. */
export function world3dPressHitsModel(press: { readonly clientX: number; readonly clientY: number }, instances: Parameters<typeof resolveClickInstanceId>[0], meshes: Parameters<typeof resolveClickInstanceId>[1], rect: DOMRect, camera: ThreeCamera, section?: World3dSection): boolean {
  return (resolveClickInstanceId(instances, meshes, { x: press.clientX - rect.left, y: press.clientY - rect.top }, rect, camera, section) ?? null) !== null;
}

const NAVIGATION_HINTS = {
  en: "Orbit with middle drag, Alt+drag or the arrow keys. Pan with right drag, Shift+middle drag or Shift+arrow keys. Zoom with + and −.",
  de: "Drehen mit mittlerer Maustaste, Alt+Ziehen oder den Pfeiltasten. Verschieben mit rechter Maustaste, Umschalt+mittlerer Maustaste oder Umschalt+Pfeiltasten. Zoomen mit + und −.",
} as const;

/** 🧭️ How to move the camera while a tool holds the left button. */
export function world3dArmedNavigationHint(locale: string | undefined): string {
  return localizedLabelTextV1(NAVIGATION_HINTS, locale ?? "");
}

/** 🎯️ The marker whose press target lies under the pointer, the nearest first. This is the marker a left click takes, also where a part partly covers it. */
export function world3dPointedMarkerV1(markers: readonly WorldVortexRecord[], press: { readonly clientX: number; readonly clientY: number }, rect: { readonly left: number; readonly top: number; readonly width: number; readonly height: number }, camera: ThreeCamera): WorldVortexRecord | null {
  const ray = worldRayFromNdc(((press.clientX - rect.left) / rect.width) * 2 - 1, -(((press.clientY - rect.top) / rect.height) * 2 - 1), camera);
  if (!ray) return null;
  const line = new ThreeRay(new Vector3(...ray.origin.toArray()), new Vector3(...ray.direction.toArray()));
  let nearest: WorldVortexRecord | null = null;
  let distance = Infinity;
  const met = new Vector3();
  for (const marker of markers) {
    const centre = new Vector3(marker.position[0], marker.position[1], marker.position[2]);
    const radius = worldVortexHitProxy(marker.radius).radius;
    if (line.distanceSqToPoint(centre) > radius * radius || !line.intersectSphere({ center: centre, radius } as never, met)) continue;
    const along = met.distanceTo(line.origin);
    if (along < distance) [nearest, distance] = [marker, along];
  }
  return nearest;
}

type WorldContextPickV1 = { readonly id: string | null; readonly kind: "object" | "vortex"; readonly empty?: true; readonly pick: ReturnType<typeof contextPickV1> | { readonly action: "clearSelection"; readonly args: Record<string, never> } };

/** 🖱️ What a context menu opened by pointer (secondary button, long press, ctrl click) is about, by the left click's rule: the marker under the pointer, else the instance drawn there, with the `interactionSelect` that selects it first when it is not selected yet. On empty space a scene that offers selection (it names an interaction domain) clears it, so that the empty-space menu opens. A menu from the keyboard, a running gesture or a component selection picks nothing. */
export function world3dContextPickV1(
  press: { readonly button: number; readonly ctrlKey: boolean; readonly clientX: number; readonly clientY: number },
  state: { readonly domainId: string | null | undefined; readonly granularity: string; readonly selection: { readonly ids?: readonly string[]; readonly componentIds?: readonly unknown[]; readonly engagementGesture?: boolean }; readonly instances: Parameters<typeof resolveClickInstanceId>[0]; readonly meshes: Parameters<typeof resolveClickInstanceId>[1]; readonly markers?: readonly WorldVortexRecord[]; readonly rect: DOMRect | { readonly left: number; readonly top: number }; readonly camera: Parameters<typeof resolveClickInstanceId>[4] | null; readonly section?: World3dSection },
): WorldContextPickV1 {
  const none = { id: null, kind: "object", pick: null } as const;
  if ((press.button !== 2 && !press.ctrlKey) || !state.camera) return none;
  const selected = state.selection.ids ?? [];
  const held = !state.domainId || state.selection.engagementGesture === true || (state.selection.componentIds?.length ?? 0) > 0;
  const marker = state.markers?.length ? world3dPointedMarkerV1(state.markers, press, state.rect as DOMRect, state.camera) : null;
  if (marker) {
    const target = world3dMarkerInteractionTarget("vortex", marker.fullId, marker);
    return { id: target.id, kind: "vortex", pick: held || selected.includes(target.id) ? null : contextPickV1({ domainId: state.domainId!, granularity: target.granularity }, target.id, selected) };
  }
  const id = resolveClickInstanceId(state.instances, state.meshes, { x: press.clientX - state.rect.left, y: press.clientY - state.rect.top }, state.rect as DOMRect, state.camera, state.section) ?? null;
  if (id === null) return { ...none, empty: true, pick: !held && selected.length > 0 ? { action: "clearSelection", args: {} } : null };
  if (held || selected.includes(id)) return { id, kind: "object", pick: null };
  const target = world3dInstanceInteractionTarget(state.instances, id, state.granularity);
  return { id, kind: "object", pick: contextPickV1({ domainId: state.domainId!, granularity: target.granularity }, target.id, selected) };
}

/** 🧹️ Whether the select tool shows a selection a touch user can clear. */
export function world3dTouchClearableV1(activeUtility: string | null | undefined, selection: { readonly ids?: readonly unknown[]; readonly componentIds?: readonly unknown[] }): boolean {
  return (!activeUtility || activeUtility.startsWith("select")) && ((selection.ids?.length ?? 0) > 0 || (selection.componentIds?.length ?? 0) > 0);
}
