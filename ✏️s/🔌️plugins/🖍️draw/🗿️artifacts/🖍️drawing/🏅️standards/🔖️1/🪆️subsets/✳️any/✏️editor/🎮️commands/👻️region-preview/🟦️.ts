/** 👻️ Twin of the ephemeral path-operation previews: one per app instance, never history. */
export const PREVIEW_POINT_LIMIT = 16_384;

export type PreviewPoint = [number, number];
export type PreviewSegment = { kind: "move" | "line"; to: PreviewPoint } | { kind: "close" };
export type PreviewRequest = { operation: string; ids: string[]; distance: number; join: string };
type Entry = { ticket: number; revision: string; request: PreviewRequest; outlines: PreviewSegment[][] };

const same = (left: readonly string[], right: readonly string[]): boolean => JSON.stringify([...new Set(left)].sort()) === JSON.stringify([...new Set(right)].sort());

export function outlineSegments(rings: readonly PreviewPoint[][], limit = PREVIEW_POINT_LIMIT): PreviewSegment[][] {
  const stride = Math.max(1, Math.ceil(rings.reduce((sum, ring) => sum + ring.length, 0) / Math.max(1, limit)));
  let budget = limit;
  const outlines: PreviewSegment[][] = [];
  for (const ring of rings) {
    if (budget < 2) break;
    if (ring.length <= 1) continue;
    const ringStride = Math.min(stride, Math.max(1, Math.floor((ring.length - 1) / 2)));
    const segments: PreviewSegment[] = [{ kind: "move", to: ring[0]! }];
    for (let index = ringStride; index < ring.length && segments.length < budget; index += ringStride) {
      segments.push({ kind: "line", to: ring[index]! });
    }
    budget -= segments.length;
    segments.push({ kind: "close" });
    outlines.push(segments);
  }
  return outlines;
}

export class RegionPreviews {
  #tickets = 0;
  #entries = new Map<number, Entry>();

  begin(instance: number, revision: string, request: PreviewRequest): number {
    const previous = this.#entries.get(instance);
    const outlines = previous && previous.revision === revision && JSON.stringify(previous.request.ids) === JSON.stringify(request.ids) ? previous.outlines : [];
    this.#entries.set(instance, { ticket: ++this.#tickets, revision, request, outlines });
    return this.#tickets;
  }

  finish(instance: number, ticket: number, rings: readonly PreviewPoint[][]): boolean {
    const entry = this.#entries.get(instance);
    if (entry?.ticket !== ticket) return false;
    entry.outlines = outlineSegments(rings);
    return true;
  }

  request(instance: number, revision: string): PreviewRequest | null {
    const entry = this.#entries.get(instance);
    return entry?.revision === revision ? entry.request : null;
  }

  outlines(instance: number, revision: string, selection: readonly string[]): PreviewSegment[][] {
    const entry = this.#entries.get(instance);
    return entry?.revision === revision && same(entry.request.ids, selection) ? entry.outlines : [];
  }

  cancel(instance: number): boolean {
    return this.#entries.delete(instance);
  }
}
