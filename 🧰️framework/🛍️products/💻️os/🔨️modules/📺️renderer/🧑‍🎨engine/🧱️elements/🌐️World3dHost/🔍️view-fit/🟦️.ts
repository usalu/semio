/** 🔍️ Zoom to everything and to the selection in a 3D world: the bounds come from the meshes the host holds, the camera flies there briefly, at once under reduced motion. */
import { uiDataLabel, type ContextMenuItem } from "@semio-tech/ui-react";
import { localizedTextsV1 } from "../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";
import { worldInstancePoint, type WorldInstanceRecord, type WorldMeshRecord, type WorldVortexRecord } from "../🔭️scene-schema/🟦️.ts";

export type WorldBoundsV1 = readonly [readonly [number, number, number], readonly [number, number, number]];

/** ⏱️ How long the camera flies to a fit. */
export const WORLD_VIEW_FIT_MS = 200;

/** 🧮️ Above this many instance vertices a fit reads each mesh's box once instead of every vertex of every instance. */
export const WORLD_FIT_VERTEX_BUDGET = 2_000_000;

const BOXES = new WeakMap<ArrayLike<number>, readonly number[]>();

function corners(vertices: ArrayLike<number>): readonly number[] {
  let known = BOXES.get(vertices);
  if (!known) {
    const low = [Infinity, Infinity, Infinity];
    const high = [-Infinity, -Infinity, -Infinity];
    for (let at = 0; at + 2 < vertices.length; at += 3) for (let axis = 0; axis < 3; axis++) {
      low[axis] = Math.min(low[axis]!, vertices[at + axis]!);
      high[axis] = Math.max(high[axis]!, vertices[at + axis]!);
    }
    BOXES.set(vertices, (known = Array.from({ length: 8 }, (_unused, corner) => [0, 1, 2].map((axis) => (corner & (1 << axis) ? high : low)[axis]!)).flat()));
  }
  return known;
}

/** 📦️ The box around the instances named by `ids` (all of them when `null`), from each mesh's vertices under the instance's scale, rotation and place; an instance without vertices counts as its place. */
export function worldFitBoundsV1(instances: readonly WorldInstanceRecord[], meshes: readonly WorldMeshRecord[], ids: ReadonlySet<string> | null): WorldBoundsV1 | null {
  const byId = new Map(meshes.map((mesh) => [mesh.id, mesh.data]));
  const minimum: [number, number, number] = [Infinity, Infinity, Infinity];
  const maximum: [number, number, number] = [-Infinity, -Infinity, -Infinity];
  const named = instances.filter((instance) => !instance.provisional && (!ids || ids.has(instance.id) || Boolean(instance.interactionId && ids.has(instance.interactionId))));
  const verticesOf = (instance: WorldInstanceRecord): readonly ArrayLike<number>[] => {
    const data = instance.meshId && byId.get(instance.meshId);
    return data ? [data.positions, ...(data.edgePositions ? [data.edgePositions] : [])] : [[0, 0, 0]];
  };
  const boxed = named.reduce((total, instance) => total + verticesOf(instance).reduce((count, vertices) => count + vertices.length / 3, 0), 0) > WORLD_FIT_VERTEX_BUDGET;
  for (const instance of named) for (const source of verticesOf(instance)) {
    if (source.length < 3) continue;
    const vertices = boxed ? corners(source) : source;
    for (let at = 0; at + 2 < vertices.length; at += 3) {
      const point = worldInstancePoint(instance, vertices[at]!, vertices[at + 1]!, vertices[at + 2]!);
      for (let axis = 0; axis < 3; axis++) {
        minimum[axis] = Math.min(minimum[axis]!, point[axis]!);
        maximum[axis] = Math.max(maximum[axis]!, point[axis]!);
      }
    }
  }
  return minimum[0] <= maximum[0] ? [minimum, maximum] : null;
}

/** 🌪️ `bounds` grown by the markers `ids` names (by interaction id or full id), each as wide as its radius. */
export function worldMarkerFitBoundsV1(markers: readonly Pick<WorldVortexRecord, "fullId" | "interactionId" | "position" | "radius">[], ids: ReadonlySet<string>, bounds: WorldBoundsV1 | null): WorldBoundsV1 | null {
  let grown = bounds;
  for (const marker of markers) {
    if (!ids.has(marker.fullId) && !(marker.interactionId !== undefined && ids.has(marker.interactionId))) continue;
    const reach = marker.radius ?? 0;
    const [low, high] = grown ?? [marker.position, marker.position];
    grown = [
      [0, 1, 2].map((axis) => Math.min(low[axis]!, marker.position[axis]! - reach)) as [number, number, number],
      [0, 1, 2].map((axis) => Math.max(high[axis]!, marker.position[axis]! + reach)) as [number, number, number],
    ];
  }
  return grown;
}

const VIEW_ROWS = {
  en: { fit: "Fit view", selection: "Focus selection" },
  de: { fit: "Ansicht einpassen", selection: "Auswahl fokussieren" },
} as const;

/** 🎯️ Whether the app's own rows already offer focusing the selection, at any depth. */
export function worldMenuOffersFocusV1(specs: readonly { readonly action?: string | null; readonly children?: readonly unknown[] | null }[]): boolean {
  return specs.some((spec) => spec.action === "focusSelection" || worldMenuOffersFocusV1((spec.children ?? []) as Parameters<typeof worldMenuOffersFocusV1>[0]));
}

/** 🔍️ The view rows the world adds to its context menu, labelled in the reader's language, with their keys: an app that offers focusing itself keeps its own row. */
export function worldViewMenuRowsV1(locale: string, fit: (scope: "all" | "selection") => void, hasSelection: boolean, appFocuses = false): ContextMenuItem[] {
  const text = localizedTextsV1<keyof typeof VIEW_ROWS.en>(VIEW_ROWS, locale);
  return [
    { id: "world.view.separator", separator: true },
    { id: "world.view.fit", label: uiDataLabel(text.fit), shortcut: "Shift+1", onSelect: () => fit("all") },
    ...(appFocuses ? [] : [{ id: "world.view.focus-selection", label: uiDataLabel(text.selection), shortcut: "Shift+2", disabled: !hasSelection, onSelect: () => fit("selection") }]),
  ];
}

/** 🛫️ The eased share of a flight that has run `elapsed` ms; `1` at once under reduced motion. */
export function worldViewFitShareV1(elapsed: number, reducedMotion: boolean): number {
  const share = reducedMotion ? 1 : Math.min(Math.max(elapsed / WORLD_VIEW_FIT_MS, 0), 1);
  return share * share * (3 - 2 * share);
}
