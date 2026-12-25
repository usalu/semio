/** ♻️ Keeps what one window shows as the same object for as long as nothing it is built from changed, so a tool key or a refresh of one window leaves the others unrendered. */

/** 🟰️ Whether two inputs say the same: the same value, or plain data (records and lists, as it comes off the wire) with the same content. Functions, elements, stores and class instances are only equal to themselves. */
export function sameWindowInputV1(left: unknown, right: unknown): boolean {
  if (Object.is(left, right)) return true;
  if (typeof left !== "object" || typeof right !== "object" || left === null || right === null) return false;
  if (Array.isArray(left)) return Array.isArray(right) && left.length === right.length && left.every((entry, index) => sameWindowInputV1(entry, right[index]));
  if (Object.getPrototypeOf(left) !== Object.prototype || Object.getPrototypeOf(right) !== Object.prototype || "$$typeof" in left || "$$typeof" in right) return false;
  const keys = Object.keys(left);
  return keys.length === Object.keys(right).length && keys.every((key) => Object.hasOwn(right, key) && sameWindowInputV1((left as Record<string, unknown>)[key], (right as Record<string, unknown>)[key]));
}

export type WindowDescriptorCacheV1<Descriptor> = Readonly<{
  /** 🪟️ The kept descriptor of `id` while its `inputs` say the same, a newly built one otherwise. Every value `build` reads has to be among them. */
  take: (id: string, inputs: readonly unknown[], build: () => Descriptor) => Descriptor;
  /** 🧹️ Forgets every window that is not shown any more. */
  keep: (ids: ReadonlySet<string>) => void;
}>;

export function createWindowDescriptorCacheV1<Descriptor>(): WindowDescriptorCacheV1<Descriptor> {
  const kept = new Map<string, { readonly inputs: readonly unknown[]; readonly descriptor: Descriptor }>();
  return {
    take: (id, inputs, build) => {
      const known = kept.get(id);
      if (known && known.inputs.length === inputs.length && inputs.every((input, index) => sameWindowInputV1(known.inputs[index], input))) return known.descriptor;
      const descriptor = build();
      kept.set(id, { inputs, descriptor });
      return descriptor;
    },
    keep: (ids) => { for (const id of [...kept.keys()]) if (!ids.has(id)) kept.delete(id); },
  };
}
