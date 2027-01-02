/** 🔖️ Selection, hover, preview and drag ids name either an instance or the entity several instances draw
 * (`interactionId`); this resolves them to instance ids. The map is built once per instances change.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | instance-layers}; pinned by `🧫️fixtures/🔖️instance-aliases.json`.
 */
import { type WorldInstanceRecord } from "../../🔭️scene-schema/🟦️.ts";

export type WorldInstanceAliases = ReadonlyMap<string, readonly string[]>;

const exactInstancesByRoster = new WeakMap<readonly WorldInstanceRecord[], Map<string, WorldInstanceRecord>>();

/** 🧭️ Resolves a concrete draw instance, indexing each immutable roster once on first use. */
export function worldInstanceByIdV1(instances: readonly WorldInstanceRecord[], id: string): WorldInstanceRecord | undefined {
  let index = exactInstancesByRoster.get(instances);
  if (!index) {
    index = new Map();
    for (const instance of instances) {
      const currentId = instance.id;
      if (!index.has(currentId)) index.set(currentId, instance);
    }
    exactInstancesByRoster.set(instances, index);
  }
  return index.get(id);
}

export function worldInstanceAliases(instances: readonly Pick<WorldInstanceRecord, "id" | "interactionId">[]): WorldInstanceAliases {
  const aliases = new Map<string, string[]>();
  const add = (name: string, id: string) => {
    const known = aliases.get(name);
    if (!known) aliases.set(name, [id]);
    else if (known[known.length - 1] !== id) known.push(id);
  };
  for (const instance of instances) {
    add(instance.id, instance.id);
    if (instance.interactionId !== undefined) add(instance.interactionId, instance.id);
  }
  return aliases;
}

/** 🪢️ Every instance id the given ids stand for; an id no instance answers to stays as it is. */
export function worldInstanceIdSet(aliases: WorldInstanceAliases, ids: Iterable<string>): Set<string> {
  const out = new Set<string>();
  for (const id of ids) for (const resolved of aliases.get(id) ?? [id]) out.add(resolved);
  return out;
}

/** 🖱️ The authored hover roster is authoritative when present. A lone hover id expands through the instance aliases. */
export function worldHoveredInstanceIds(aliases: WorldInstanceAliases, hoveredIds: readonly string[] | null | undefined, hoveredId: string | null | undefined): Set<string> | null {
  if (hoveredIds) return worldInstanceIdSet(aliases, hoveredIds);
  if (!hoveredId) return null;
  const resolved = aliases.get(hoveredId);
  return !resolved || (resolved.length === 1 && resolved[0] === hoveredId) ? null : new Set(resolved);
}
