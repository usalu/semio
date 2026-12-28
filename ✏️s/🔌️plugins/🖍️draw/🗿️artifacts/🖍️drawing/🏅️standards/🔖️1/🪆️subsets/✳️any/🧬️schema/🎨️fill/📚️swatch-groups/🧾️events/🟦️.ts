/** 🧾️ The persisted swatch events: what each does to the groups and the events that undo it; twin of the Rust module. */
import { applySwatchOperation, type Swatch, type SwatchColor, type SwatchGroup, type SwatchOperation, type SwatchRefusal } from "../🟦️.ts";

/** 📍️ A swatch and where it goes. */
export interface PlacedSwatch {
  readonly group: string;
  readonly index: number;
  readonly swatch: Swatch;
}

/** 🧾️ One event of the swatch library. Indices count positions and are clamped; `moveSwatch.index` counts without the moved swatch. */
export type SwatchEvent =
  | { readonly kind: "createGroup"; readonly group: SwatchGroup; readonly index: number }
  | { readonly kind: "deleteGroup"; readonly id: string }
  | { readonly kind: "renameGroup"; readonly id: string; readonly name: string }
  | { readonly kind: "createSwatches"; readonly swatches: readonly PlacedSwatch[] }
  | { readonly kind: "deleteSwatches"; readonly ids: readonly string[] }
  | { readonly kind: "moveSwatch"; readonly id: string; readonly group: string; readonly index: number }
  | { readonly kind: "renameSwatch"; readonly id: string; readonly name: string }
  | { readonly kind: "recolourSwatch"; readonly id: string; readonly color: SwatchColor }
  | { readonly kind: "setSwatchGlobal"; readonly id: string; readonly global: boolean };

/** ⚙️ The groups after an event; `unchanged` when it changes nothing, as a repeated delete does. */
export type SwatchEventResult = { readonly groups: readonly SwatchGroup[] } | { readonly unchanged: true } | { readonly refusal: SwatchRefusal };

type Applied = { readonly groups: readonly SwatchGroup[] } | { readonly refusal: SwatchRefusal };

const operated = (groups: readonly SwatchGroup[], operation: SwatchOperation): Applied => applySwatchOperation(groups, operation);

function added(start: readonly SwatchGroup[], group: string, swatches: readonly Swatch[], index: number): Applied {
  let groups = start;
  for (const swatch of swatches) {
    const next = operated(groups, { kind: "addSwatch", group, swatch });
    if ("refusal" in next) return next;
    groups = next.groups;
  }
  return {
    groups: groups.map(entry => {
      if (entry.id !== group) return entry;
      const old = entry.swatches.slice(0, entry.swatches.length - swatches.length);
      const at = Math.min(index, old.length);
      return { ...entry, swatches: [...old.slice(0, at), ...entry.swatches.slice(old.length), ...old.slice(at)] };
    }),
  };
}

function changed(groups: readonly SwatchGroup[], event: SwatchEvent): Applied {
  switch (event.kind) {
    case "createGroup": {
      const next = operated(groups, { kind: "addGroup", id: event.group.id, name: event.group.name });
      if ("refusal" in next) return next;
      const at = Math.min(event.index, next.groups.length - 1);
      const last = next.groups.at(-1)!;
      return added([...next.groups.slice(0, at), last, ...next.groups.slice(at, -1)], last.id, event.group.swatches, 0);
    }
    case "deleteGroup":
      return groups.some(group => group.id === event.id) ? operated(groups, { kind: "removeGroup", id: event.id }) : { groups };
    case "renameGroup":
      return operated(groups, { kind: "renameGroup", id: event.id, name: event.name });
    case "createSwatches": {
      let next = groups;
      for (const placed of event.swatches) {
        if (!next.some(group => group.id === placed.group)) return { refusal: "unknownGroup" };
        const result = added(next, placed.group, [placed.swatch], placed.index);
        if ("refusal" in result) return result;
        next = result.groups;
      }
      return { groups: next };
    }
    case "deleteSwatches":
      return { groups: groups.map(group => ({ ...group, swatches: group.swatches.filter(swatch => !event.ids.includes(swatch.id)) })) };
    case "moveSwatch": {
      const target = groups.find(group => group.id === event.group);
      if (!target) return { refusal: "unknownGroup" };
      return operated(groups, { kind: "moveSwatch", id: event.id, group: event.group, index: Math.min(event.index, target.swatches.filter(swatch => swatch.id !== event.id).length) });
    }
    case "renameSwatch":
      return operated(groups, { kind: "renameSwatch", id: event.id, name: event.name });
    case "recolourSwatch":
      return operated(groups, { kind: "recolourSwatch", id: event.id, color: event.color });
    case "setSwatchGlobal":
      return operated(groups, { kind: "setSwatchGlobal", id: event.id, global: event.global });
  }
}

export function applySwatchEvent(groups: readonly SwatchGroup[], event: SwatchEvent): SwatchEventResult {
  const next = changed(groups, event);
  if ("refusal" in next) return next;
  return JSON.stringify(next.groups) === JSON.stringify(groups) ? { unchanged: true } : next;
}

/** ↩️ The events that restore `base` after `event`, read from `base` only; empty when the event changes nothing there. Never more than one, so the order in which a store replays an inverse cannot matter. */
export function inverseSwatchEvent(base: readonly SwatchGroup[], event: SwatchEvent): SwatchEvent[] {
  if (!("groups" in applySwatchEvent(base, event))) return [];
  const place = (id: string) => base.flatMap(group => group.swatches.map((swatch, index) => ({ group, index, swatch }))).find(entry => entry.swatch.id === id)!;
  switch (event.kind) {
    case "createGroup":
      return [{ kind: "deleteGroup", id: event.group.id }];
    case "deleteGroup": {
      const index = base.findIndex(group => group.id === event.id);
      return [{ kind: "createGroup", group: base[index]!, index }];
    }
    case "renameGroup":
      return [{ kind: "renameGroup", id: event.id, name: base.find(group => group.id === event.id)!.name }];
    case "createSwatches":
      return [{ kind: "deleteSwatches", ids: event.swatches.map(placed => placed.swatch.id) }];
    case "deleteSwatches":
      return [{ kind: "createSwatches", swatches: base.flatMap(group => group.swatches.flatMap((swatch, index) => (event.ids.includes(swatch.id) ? [{ group: group.id, index, swatch }] : []))) }];
    case "moveSwatch": {
      const old = place(event.id);
      return [{ kind: "moveSwatch", id: event.id, group: old.group.id, index: old.index }];
    }
    case "renameSwatch":
      return [{ kind: "renameSwatch", id: event.id, name: place(event.id).swatch.name }];
    case "recolourSwatch":
      return [{ kind: "recolourSwatch", id: event.id, color: place(event.id).swatch.color }];
    case "setSwatchGlobal":
      return [{ kind: "setSwatchGlobal", id: event.id, global: place(event.id).swatch.global }];
  }
}
