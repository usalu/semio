/** 🚪️ The IO entry graph: fidelity and confidence ranking, the entry graph of hops between dialects, `ioRun` and `ioIdentify`.
 *
 * 🧱️ Child module of `🎠️kernel`; importers import this module directly, and the kernel package entry {@link ../📦️packages/🟦️typescript/🟦️.ts} lists its public names.
 */

import { type ArtifactDialect } from "@semio-tech/schema-ts/artifact-reference";
import { CARRIER_BINARY, CARRIER_TEXT, dialectCoordinate, type IoFidelity, type IoEntryDescriptor, type IoRoute } from "../../🚪️io/🧬️schema/📦️packages/🟦️typescript/🟦️.ts";
import { dialectEquals } from "../🔀️dialect-equality/🟦️.ts";

// #region 🎠️Kernel
//#region 🔖️IoRouter
function ioFidelityRank(fidelity: IoFidelity): number {
  switch (fidelity) {
    case "Exact":
      return 3;
    case "Canonical":
      return 2;
    case "Semantic":
      return 1;
    case "Lossy":
      return 0;
  }
}

function ioFidelityFromRank(rank: number): IoFidelity {
  if (rank >= 3) return "Exact";
  if (rank === 2) return "Canonical";
  if (rank === 1) return "Semantic";
  return "Lossy";
}

/** 🎚️ Mirrors Rust `io_schema::Confidence` — how sure an `io-identify`/`io-sniff` is that a payload
 * is a given dialect. Same no-`rename_all` wire form as {@link IoFidelity}. */
export type IoConfidence = "None" | "Low" | "Medium" | "High";

function ioConfidenceRank(confidence: IoConfidence): number {
  switch (confidence) {
    case "None":
      return 0;
    case "Low":
      return 1;
    case "Medium":
      return 2;
    case "High":
      return 3;
  }
}

/** 🌉️ Inverse of {@link ioConfidenceRank} — the WIT `io-sniff` guest export returns a raw `u8` rank
 * byte (`Confidence::rank()`); the caller of {@link ioIdentify} reconstructs the typed value. */
export function ioConfidenceFromRank(rank: number): IoConfidence {
  if (rank >= 3) return "High";
  if (rank === 2) return "Medium";
  if (rank === 1) return "Low";
  return "None";
}

/** 📏️ The longest route the graph resolves — mirrors Rust `io_schema::IO_ROUTE_MAX_HOPS`. */
export const IO_ROUTE_MAX_HOPS = 8;

/** 🔡️ Orders two coordinates by their UTF-8 bytes (code point order), as Rust `str::cmp` does. */
function compareCoordinates(left: string, right: string): number {
  const a = Array.from(left);
  const b = Array.from(right);
  for (let index = 0; index < a.length && index < b.length; index++) {
    const difference = a[index]!.codePointAt(0)! - b[index]!.codePointAt(0)!;
    if (difference !== 0) return difference;
  }
  return a.length - b.length;
}

type Edge = { readonly source: string; readonly target: string; readonly rank: number; readonly descriptor: IoEntryDescriptor };

/** 🔎️ The shortest route within `limit` hops, taking at every node the smallest next coordinate that still reaches `goal` in time. */
function shortestRoute(edges: readonly Edge[], start: string, goal: string, limit: number): Edge[] | undefined {
  const outgoing = new Map<string, Edge[]>();
  const incoming = new Map<string, string[]>();
  for (const edge of edges) {
    (outgoing.get(edge.source) ?? outgoing.set(edge.source, []).get(edge.source)!).push(edge);
    (incoming.get(edge.target) ?? incoming.set(edge.target, []).get(edge.target)!).push(edge.source);
  }
  const distance = new Map<string, number>([[goal, 0]]);
  const queue = [goal];
  for (let head = 0; head < queue.length; head++) {
    const next = distance.get(queue[head]!)! + 1;
    if (next > limit) break;
    for (const source of incoming.get(queue[head]!) ?? []) {
      if (distance.has(source)) continue;
      distance.set(source, next);
      queue.push(source);
    }
  }
  const length = distance.get(start);
  if (length === undefined) return undefined;
  const hops: Edge[] = [];
  let node = start;
  for (let remaining = length - 1; remaining >= 0; remaining--) {
    let best: Edge | undefined;
    for (const edge of outgoing.get(node) ?? []) {
      if (distance.get(edge.target) === remaining && (!best || compareCoordinates(edge.target, best.target) < 0)) best = edge;
    }
    if (!best) return undefined;
    hops.push(best);
    node = best.target;
  }
  return hops;
}

/** 🗂️ One plugin's `list-io-entries` roster, as `IoEntryGraph.build` consumes it. */
export type IoEntryGraphPlugin = {
  readonly pluginId: string;
  readonly entries: readonly IoEntryDescriptor[];
};

/** ⚠️ One plugin excluded from an {@link IoEntryGraph} and the hop that excluded it. */
export type IoEntryConflict = { readonly pluginId: string; readonly entry: string; readonly ownerPluginId: string };

function ioEntryKey(from: ArtifactDialect, into: ArtifactDialect): string {
  return `${dialectCoordinate(from)}->${dialectCoordinate(into)}`;
}

/**
 * 🧭️ TS twin of the host `IoRouter`'s NEW io-mechanism graph (`💻️os/🔌️plugin/🖥️host/🦀️.rs`,
 * region `🔖️IoRouter` — the `io_entries`/`resolve_io_route`/`run_io`/`identify` additions,
 * `📓️w1-d-report.md`). `(from, into) -> owning pluginId` merged from every loaded plugin's
 * `list-io-entries` roster, plus deterministic route resolution: highest minimum fidelity, then
 * fewest hops, then byte-wise coordinate order — a pure function of the (from,into) KEY SET, never of
 * plugin registration order. Parity with the Rust side is asserted by running the identical fixture
 * through both.
 */
export class IoEntryGraph {
  /** ⚠️ Plugins left out of the graph because a hop of theirs is already owned by an earlier plugin. */
  readonly conflicts: readonly IoEntryConflict[];
  private readonly ownerByEntry: ReadonlyMap<string, { readonly pluginId: string; readonly descriptor: IoEntryDescriptor }>;

  private constructor(
    ownerByEntry: ReadonlyMap<string, { readonly pluginId: string; readonly descriptor: IoEntryDescriptor }>,
    conflicts: readonly IoEntryConflict[],
  ) {
    this.conflicts = conflicts;
    this.ownerByEntry = ownerByEntry;
  }

  /** 🏗️ Merges every `(pluginId, entries)` roster into one graph — mirrors Rust `IoRouter::register_plugin`'s io-entries half.
   * Registration is all-or-nothing per plugin: a plugin claiming a `(from,into)` hop another one owns adds no hop at all and is
   * reported in {@link IoEntryGraph.conflicts}; re-declaring its own hop is idempotent (first declaration wins). */
  static build(plugins: readonly IoEntryGraphPlugin[]): IoEntryGraph {
    const ownerByEntry = new Map<string, { readonly pluginId: string; readonly descriptor: IoEntryDescriptor }>();
    const conflicts: IoEntryConflict[] = [];
    for (const { pluginId, entries } of plugins) {
      const rows = entries.map((descriptor) => [ioEntryKey(descriptor.from, descriptor.into), descriptor] as const);
      const taken = rows.find(([key]) => ownerByEntry.has(key) && ownerByEntry.get(key)!.pluginId !== pluginId);
      if (taken) {
        conflicts.push({ pluginId, entry: taken[0], ownerPluginId: ownerByEntry.get(taken[0])!.pluginId });
        continue;
      }
      for (const [key, descriptor] of rows) if (!ownerByEntry.has(key)) ownerByEntry.set(key, { pluginId, descriptor });
    }
    return new IoEntryGraph(ownerByEntry, conflicts);
  }

  /** 🛤️ The best route `from -> into` of at most `maxHops` (clamped to {@link IO_ROUTE_MAX_HOPS}) hops, ranked by highest
   * minimum fidelity, then fewest hops, then the byte-wise smallest sequence of visited coordinates — the TS twin of Rust
   * `io_schema::best_io_route`, proven equal by the shared fixture `🚪️io/🧭️route/🧫️fixtures`. One breadth-first search per
   * fidelity level, so the cost is linear in the graph size. */
  route(from: ArtifactDialect, into: ArtifactDialect, maxHops: number = IO_ROUTE_MAX_HOPS): IoRoute {
    const limit = Math.min(maxHops, IO_ROUTE_MAX_HOPS);
    const start = dialectCoordinate(from);
    const goal = dialectCoordinate(into);
    const fail = () => new Error(`no io route from ${start} to ${goal} within ${limit} hops`);
    if (start === goal) throw fail();
    const edges: Edge[] = Array.from(this.ownerByEntry.values(), ({ descriptor }) => ({ source: dialectCoordinate(descriptor.from), target: dialectCoordinate(descriptor.into), rank: ioFidelityRank(descriptor.fidelity), descriptor }));
    for (let floor = ioFidelityRank("Exact"); floor >= ioFidelityRank("Lossy"); floor--) {
      const hops = shortestRoute(edges.filter((edge) => edge.rank >= floor), start, goal, limit);
      if (hops) return { hops: hops.map((edge) => edge.descriptor), fidelity: ioFidelityFromRank(Math.min(...hops.map((edge) => edge.rank))) };
    }
    throw fail();
  }

  /** 🪪️ The plugin that owns hop `(from,into)`, or `undefined`. */
  ownerOf(from: ArtifactDialect, into: ArtifactDialect): string | undefined {
    return this.ownerByEntry.get(ioEntryKey(from, into))?.pluginId;
  }

  /** 🔍️ Every registered hop whose `from` is `carrier` and which declares a `sniff` — the fan-out
   * set {@link ioIdentify} sniffs, mirrors Rust `IoRouter::identify`'s carrier filter. */
  carrierEntries(carrier: ArtifactDialect): ReadonlyArray<{ readonly into: ArtifactDialect; readonly pluginId: string }> {
    const found: Array<{ readonly into: ArtifactDialect; readonly pluginId: string }> = [];
    for (const { pluginId, descriptor } of this.ownerByEntry.values()) {
      if (dialectEquals(descriptor.from, carrier) && descriptor.sniffs) found.push({ into: descriptor.into, pluginId });
    }
    return found;
  }
}

/** ▶️ Runs one hop of a resolved {@link IoRoute} — the caller's bridge into an actual loaded
 * plugin's `io-run` export (this domain-neutral framework module never calls a plugin worker
 * itself, same boundary {@link AppRouter}/{@link ArtifactMutationRouter} already draw). */
export type IoHopRunner = (pluginId: string, from: ArtifactDialect, into: ArtifactDialect, payload: Uint8Array) => Promise<Uint8Array> | Uint8Array;

/**
 * 🪞️ TS twin of Rust `IoRouter::run_io` — resolves the WHOLE `from -> into` route over `graph`,
 * then, BEFORE running any hop, refuses the ENTIRE route (no partial execution) if any hop is
 * owned by `callingPluginId` itself: executing that hop would call back into the calling plugin's
 * own in-flight worker call — the same reentrancy hazard the Rust guard exists to prevent. Each
 * hop's output payload feeds the next hop's input via `runHop`.
 */
export async function ioRun(graph: IoEntryGraph, callingPluginId: string, from: ArtifactDialect, into: ArtifactDialect, payload: Uint8Array, runHop: IoHopRunner, maxHops: number = IO_ROUTE_MAX_HOPS): Promise<Uint8Array> {
  const route = graph.route(from, into, maxHops);
  const hops = route.hops.map((hop) => {
    const owner = graph.ownerOf(hop.from, hop.into);
    if (owner === undefined) throw new Error(`io-run: hop ${dialectCoordinate(hop.from)} -> ${dialectCoordinate(hop.into)} vanished from the graph between resolve and execute`);
    if (owner === callingPluginId) {
      throw new Error(
        `io-run refused: hop ${dialectCoordinate(hop.from)} -> ${dialectCoordinate(hop.into)} is owned by the calling plugin ${JSON.stringify(callingPluginId)} itself — executing it would re-enter that plugin's own in-flight worker call`,
      );
    }
    return { hop, owner };
  });
  let current = payload;
  for (const { hop, owner } of hops) {
    current = await runHop(owner, hop.from, hop.into, current);
  }
  return current;
}

/** 👃️ Sniffs one plugin's `(from,into)` hop — the caller's bridge into an actual loaded plugin's
 * `io-sniff` export, returning the raw `Confidence::rank()` byte. Same DI boundary as {@link IoHopRunner}. */
export type IoSniffRunner = (pluginId: string, from: ArtifactDialect, into: ArtifactDialect, payload: Uint8Array) => Promise<number> | number;

/** 🪪️ Every carrier whose entries may identify `payload` handed over as `carrier` — mirrors Rust `IoPayload::carriers`: raw
 * bytes that are UTF-8 are also the text carrier's. */
function identifyingCarriers(carrier: ArtifactDialect, payload: Uint8Array): readonly ArtifactDialect[] {
  if (!dialectEquals(carrier, CARRIER_BINARY)) return [carrier];
  try {
    new TextDecoder("utf-8", { fatal: true }).decode(payload);
  } catch {
    return [carrier];
  }
  return [CARRIER_BINARY, CARRIER_TEXT];
}

/** 🕵️ TS twin of Rust `IoRouter::identify` — fans {@link IoSniffRunner} out across every OTHER plugin's entries of each carrier
 * that may identify the payload (skipping `callingPluginId`'s own, same reentrancy reason {@link ioRun} refuses a self-owned
 * hop), keeps each dialect once at its highest confidence, sorted by confidence descending then coordinate ascending. */
export async function ioIdentify(graph: IoEntryGraph, callingPluginId: string, carrier: ArtifactDialect, payload: Uint8Array, sniffHop: IoSniffRunner): Promise<ReadonlyArray<readonly [ArtifactDialect, IoConfidence]>> {
  const best = new Map<string, [ArtifactDialect, IoConfidence]>();
  for (const from of identifyingCarriers(carrier, payload)) {
    for (const { into, pluginId } of graph.carrierEntries(from)) {
      if (pluginId === callingPluginId) continue;
      const confidence = ioConfidenceFromRank(await sniffHop(pluginId, from, into, payload));
      const previous = best.get(dialectCoordinate(into));
      if (confidence !== "None" && (!previous || ioConfidenceRank(confidence) > ioConfidenceRank(previous[1]))) best.set(dialectCoordinate(into), [into, confidence]);
    }
  }
  return Array.from(best.values()).sort((a, b) => ioConfidenceRank(b[1]) - ioConfidenceRank(a[1]) || compareCoordinates(dialectCoordinate(a[0]), dialectCoordinate(b[0])));
}
//#endregion 🔖️IoRouter
// #endregion 🎠️Kernel
