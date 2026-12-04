/** 🗃️ Retains exactly the request IDs already completed by one actor activation. */
import { wireRespondAnswer } from "../🟦️.ts";
import type { WireVariant } from "../🔖️turn-result/🟦️.ts";

export function createRetiredRequests() {
  const ranges: { first: bigint; last: bigint }[] = [];
  const retire = (id: bigint): void => {
    if (id <= 0n || id > 0xffffffffffffffffn) throw new Error("respond.request-id-invalid");
    let index = 0;
    while (index < ranges.length && ranges[index].last + 1n < id) index++;
    if (index === ranges.length || id + 1n < ranges[index].first) { ranges.splice(index, 0, { first: id, last: id }); return; }
    const range = ranges[index];
    if (id < range.first) range.first = id;
    if (id > range.last) range.last = id;
    while (index + 1 < ranges.length && ranges[index + 1].first <= range.last + 1n) {
      const next = ranges.splice(index + 1, 1)[0];
      if (next.last > range.last) range.last = next.last;
    }
  };
  const has = (id: bigint): boolean => ranges.some(range => range.first <= id && id <= range.last);
  return { retire, has };
}

/** 📥️ Accepts only late responses to request IDs owned by this activation. */
export function retiredResponsesOnly(effects: readonly WireVariant[], retired: ReturnType<typeof createRetiredRequests>): boolean {
  return effects.every(effect => effect.tag === "respond" && retired.has(wireRespondAnswer(effect).respond.req));
}
