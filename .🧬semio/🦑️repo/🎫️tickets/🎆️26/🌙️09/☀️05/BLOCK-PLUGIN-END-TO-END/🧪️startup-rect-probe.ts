/** 📐️ Opt-in diagnostic: count rectangle reads by caller stack and named phase. */
export function installStartupRectProbe(): void {
  const descriptor = Object.getOwnPropertyDescriptor(Element.prototype, "getBoundingClientRect");
  if (!descriptor || typeof descriptor.value !== "function") throw new Error("rectangle probe unavailable");
  const original = descriptor.value as (this: Element) => DOMRect;
  const buckets = new Map<string, { total: number; overflow: number; stacks: Map<string, number> }>();
  let phase = "mount";
  const snapshot = () => Object.fromEntries([...buckets].map(([name, bucket]) => [name, {
    total: bucket.total, overflow: bucket.overflow,
    stacks: [...bucket.stacks].map(([stack, count]) => ({ stack, count })).sort((a, b) => b.count - a.count),
  }]));
  Object.defineProperty(Element.prototype, "getBoundingClientRect", { ...descriptor, value: function(this: Element) {
    const result = original.call(this);
    let bucket = buckets.get(phase);
    if (!bucket) { bucket = { total: 0, overflow: 0, stacks: new Map() }; buckets.set(phase, bucket); }
    bucket.total++;
    const stack = (new Error().stack ?? "unavailable").slice(0, 2048);
    if (bucket.stacks.has(stack) || bucket.stacks.size < 128) bucket.stacks.set(stack, (bucket.stacks.get(stack) ?? 0) + 1);
    else bucket.overflow++;
    return result;
  } });
  (globalThis as any).__semioStartupRectProbe = {
    original,
    phase: (name: string) => { phase = name; },
    snapshot,
    stop: () => { Object.defineProperty(Element.prototype, "getBoundingClientRect", descriptor); return snapshot(); },
  };
}
