import { existsSync, readdirSync, readFileSync, renameSync, writeFileSync } from "node:fs";
import { basename, dirname, join } from "node:path";
import { ownerRecordKeyV1, ownerRecordOwnerKeyV1 } from "../📋️present/🟨️.mjs";

const SELECTION_SUFFIX_V1 = ".selection.json";

/** 🗂️ The file beside a stored owner record that names the selection the record was inferred for: a record answers for a selection only when the selection is named, because the key of a record is a digest and cannot be read back. */
export function ownerSelectionPathV1(cachePath) { return cachePath.slice(0, -".json".length) + SELECTION_SUFFIX_V1; }

/** ✍️ Names the selection of a stored record once (atomic, never rewritten): a selection that selects everything (no named targets) answers only itself and names nothing. */
export function recordOwnerSelectionV1(cachePath, { selectedTargets, selectedInputs }) {
  if (!Array.isArray(selectedTargets) || !cachePath.endsWith(".json")) return false;
  const path = ownerSelectionPathV1(cachePath);
  if (existsSync(path)) return false;
  const temporary = `${path}.${process.pid}.${Date.now()}.tmp`;
  try { writeFileSync(temporary, JSON.stringify({ version: 1, selectedTargets, selectedInputs: selectedInputs ?? [] })); renameSync(temporary, path); return true; } catch { return false; }
}

/** 🔭️ The stored records of one owner whose selection is wider than the asked one at the same inputs: every asked target is among the selected targets of the record, the record names more, the selected inputs are the same set and the record file exists. The fewest extra targets come first, so the closest record answers.
 * @see ./🧪️tests/🟦️.ts */
export function coveringOwnerSelectionsV1(directory, root, { selectedTargets, selectedInputs }) {
  if (!Array.isArray(selectedTargets)) return [];
  let names;
  try { names = readdirSync(directory); } catch { return []; }
  const own = ownerRecordOwnerKeyV1(root) + "-", asked = new Set(selectedTargets), inputs = JSON.stringify([...new Set(selectedInputs ?? [])].sort()), stem = ownerRecordKeyV1(root, { selectedTargets, selectedInputs }), present = new Set(names);
  const found = [];
  for (const name of names) {
    if (!name.startsWith(own) || !name.endsWith(SELECTION_SUFFIX_V1)) continue;
    const key = name.slice(0, -SELECTION_SUFFIX_V1.length);
    if (key === stem || !present.has(key + ".json")) continue;
    let named;
    try { named = JSON.parse(readFileSync(join(directory, name), "utf8")); } catch { continue; }
    if (named?.version !== 1 || !Array.isArray(named.selectedTargets) || !Array.isArray(named.selectedInputs)) continue;
    const wide = new Set(named.selectedTargets);
    if (wide.size <= asked.size || ![...asked].every(target => wide.has(target)) || JSON.stringify([...new Set(named.selectedInputs)].sort()) !== inputs) continue;
    found.push({ key, cachePath: join(directory, key + ".json"), selectedTargets: named.selectedTargets, selectedInputs: named.selectedInputs });
  }
  return found.sort((a, b) => a.selectedTargets.length - b.selectedTargets.length || (a.key < b.key ? -1 : 1));
}

/** 🎯️ The answer of a wide record for a narrower selection: the project with only the asked targets, or nothing when the record is a failure or lacks one of them (then the owner is inferred as before). */
export function projectOwnerValueV1(value, selectedTargets) {
  if (value === null || typeof value !== "object" || value.unavailable !== undefined || value.targets === null || typeof value.targets !== "object") return undefined;
  if (!selectedTargets.every(name => Object.hasOwn(value.targets, name))) return undefined;
  return { ...value, targets: Object.fromEntries(Object.entries(value.targets).filter(([name]) => selectedTargets.includes(name))) };
}

/** 🪄️ Answers the record of a narrow selection from the record of a wider one, when none of its own exists: the wide record must carry the digest of the very key the wide selection asks (same tree, same declaration, same inputs), its observations travel with it and are checked against the tree by the lookup that follows, so a record whose inputs differ is never returned. Answers the covering selection used, or nothing.
 * @param {{ directory: string, root: string, selection: { selectedTargets?: readonly string[] | null, selectedInputs?: readonly string[] }, cachePath: string, keyOf: (selection: { selectedTargets: readonly string[], selectedInputs: readonly string[] }) => unknown, ports: { digestOf: (key: unknown) => string, exportRecord: (path: string) => undefined | { digest: string, authority: readonly unknown[], observations: readonly unknown[], image: string }, importRecord: (path: string, portable: unknown) => Promise<boolean> } }} input
 * @see ./🧪️tests/🟦️.ts */
export async function coverOwnerRecordV1({ directory, root, selection, cachePath, keyOf, ports }) {
  if (!Array.isArray(selection.selectedTargets) || existsSync(cachePath) || basename(cachePath) !== ownerRecordKeyV1(root, selection) + ".json" || dirname(cachePath) !== directory) return undefined;
  const asked = ports.digestOf(keyOf(selection));
  for (const candidate of coveringOwnerSelectionsV1(directory, root, selection)) {
    try {
      const stored = ports.exportRecord(candidate.cachePath);
      if (stored === undefined || stored.digest !== ports.digestOf(keyOf(candidate))) continue;
      const projected = projectOwnerValueV1(JSON.parse(stored.image), selection.selectedTargets);
      if (projected === undefined) continue;
      if (await ports.importRecord(cachePath, { digest: asked, authority: stored.authority, observations: stored.observations, image: JSON.stringify(projected) })) { recordOwnerSelectionV1(cachePath, selection); return candidate; }
    } catch { continue; }
  }
  return undefined;
}
