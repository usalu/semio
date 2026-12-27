import { requiredDependencies, resolvePluginLoadOrder } from "@semio-tech/framework";
import { localProgramsV1, type LoadedProgramState } from "../../🐚️Shell/📦️program-sessions/🟦️.ts";
import type { PluginOperationSetV1 } from "../🧵️backbone-worker/🔧️plugin-install-state/🔀️operations/🟦️.ts";

type DependencyNode = Parameters<typeof resolvePluginLoadOrder>[0][number];
type DependencyWaits = Map<string, Set<string>>;
type DependencyState = { readonly waits: DependencyWaits; readonly reservations: Map<string, number> };
const stateByOperation = new WeakMap<PluginOperationSetV1, DependencyState>();

function dependencyState(operations: PluginOperationSetV1): DependencyState {
  const present = stateByOperation.get(operations);
  if (present) return present;
  const state: DependencyState = { waits: new Map(), reservations: new Map() };
  stateByOperation.set(operations, state);
  return state;
}

/** 🪪️ Projects only device-local programs into the device dependency graph. */
export function localPluginDependencyNodes(loaded: readonly LoadedProgramState[]): DependencyNode[] {
  return localProgramsV1(loaded).map(({ handle, manifest }) => ({
    pluginId: handle.pluginId,
    version: manifest.version,
    dependencies: manifest.dependencies,
  }));
}

/** 🧭️ Checks the complete post-publication graph, including dependents of a replacement. */
export function admitsPluginCandidate(candidate: DependencyNode, active: readonly DependencyNode[]): boolean {
  return admitsPluginCandidates([candidate], active);
}

/** 🧩️ Checks one proposed resident graph containing all replacement candidates. */
export function admitsPluginCandidates(candidates: readonly DependencyNode[], active: readonly DependencyNode[]): boolean {
  const ids = new Set(candidates.map(candidate => candidate.pluginId));
  if (ids.size !== candidates.length) return false;
  const graph = [...active.filter(node => !ids.has(node.pluginId)), ...candidates];
  return resolvePluginLoadOrder(graph.map(node => ({ ...node, dependencies: requiredDependencies(node) }))).errors.length === 0;
}

/** 🔗️ Finds active programs that need this prerequisite to stay loaded. */
export function hasRequiredPluginDependent(active: readonly DependencyNode[], pluginId: string): boolean {
  return active.some(node => node.pluginId !== pluginId && requiredDependencies(node).some(edge => edge.pluginId === pluginId));
}

function waitReaches(waits: DependencyWaits, start: string, target: string): boolean {
  const pending = [start];
  const seen = new Set<string>();
  while (pending.length > 0) {
    const current = pending.pop()!;
    if (current === target) return true;
    if (seen.has(current)) continue;
    seen.add(current);
    for (const next of waits.get(current) ?? []) pending.push(next);
  }
  return false;
}

/** 🔁️ Tracks an in-flight prerequisite wait and refuses edges that would deadlock. */
export async function withPluginDependency(operations: PluginOperationSetV1, owner: string, prerequisite: string, run: () => Promise<boolean>): Promise<boolean> {
  const { waits } = dependencyState(operations);
  const edges = waits.get(owner) ?? new Set<string>();
  if (edges.has(prerequisite) || waitReaches(waits, prerequisite, owner)) return false;
  edges.add(prerequisite);
  waits.set(owner, edges);
  try {
    return await run();
  } finally {
    edges.delete(prerequisite);
    if (edges.size === 0) waits.delete(owner);
  }
}

/** 🧷️ Reports a prerequisite held by an in-flight candidate publication. */
export function pluginPrerequisiteReserved(operations: PluginOperationSetV1, pluginId: string): boolean {
  return stateByOperation.get(operations)?.reservations.has(pluginId) ?? false;
}

/** 🔒️ Holds compatible prerequisite programs across the candidate's publication boundary. */
export function reservePluginPrerequisites(operations: PluginOperationSetV1, candidate: DependencyNode, active: readonly DependencyNode[], suppressed?: ReadonlySet<string>, owned?: ReadonlySet<string>): (() => void) | null {
  const byId = new Map(active.map(node => [node.pluginId, node]));
  const pending = requiredDependencies(candidate).map(edge => edge.pluginId);
  const prerequisites = new Set<string>();
  for (let index = 0; index < pending.length; index += 1) {
    const id = pending[index]!;
    if (prerequisites.has(id)) continue;
    const node = byId.get(id);
    if (!node || id === candidate.pluginId || (operations.has(id) && !owned?.has(id)) || suppressed?.has(id)) return null;
    prerequisites.add(id);
    for (const edge of requiredDependencies(node)) pending.push(edge.pluginId);
  }
  const { reservations } = dependencyState(operations);
  for (const id of prerequisites) reservations.set(id, (reservations.get(id) ?? 0) + 1);
  let released = false;
  return () => {
    if (released) return;
    released = true;
    for (const id of prerequisites) {
      const remaining = (reservations.get(id) ?? 1) - 1;
      if (remaining === 0) reservations.delete(id);
      else reservations.set(id, remaining);
    }
  };
}
