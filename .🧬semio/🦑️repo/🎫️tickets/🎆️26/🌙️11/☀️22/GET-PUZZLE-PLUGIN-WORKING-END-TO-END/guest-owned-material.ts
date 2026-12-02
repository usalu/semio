/** 🧩️ Builds the authored guest IO specimen and its independent binary64-word JSON oracle. */
import law from "../../../../../../../🌎️hub/🧩️compositions/🧩️puzzle/🧪️tests/🧫️fixtures/🧩️guest-io/🔣️.json" with { type: "json" };
import seed from "../../../../../../../✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json" with { type: "json" };

export function guestOwnedMaterial(nodes = law.material.nodes) {
  if (!Number.isSafeInteger(nodes) || nodes < 1 || nodes > law.material.nodes) throw Error("invalid authored node count");
  const native: any = structuredClone(seed.snapshot);
  const template = native.nodes[0];
  native.nodes = Array.from({ length: nodes }, (_, index) => ({
    ...structuredClone(template),
    id: `${law.material.idPrefix}${String(index).padStart(4, "0")}`,
    x: (index % law.material.columns) * law.material.spacing,
    y: Math.floor(index / law.material.columns) * law.material.spacing,
  }));
  native.edges = [];
  native.targetRegions = [];
  const expected: any = structuredClone(native);
  const pointers = new Set<string>();
  for (const path of seed.declaredJson.floatPointers) {
    pointers.add(path);
    if (path.startsWith("/nodes/0/")) {
      const suffix = path.slice("/nodes/0".length);
      for (let index = 0; index < native.nodes.length; index += 1) pointers.add(`/nodes/${index}${suffix}`);
    }
  }
  for (const path of pointers) {
    const parts = path.slice(1).split("/").map(part => part.replace(/~1/g, "/").replace(/~0/g, "~"));
    let owner = expected;
    for (const part of parts.slice(0, -1)) {
      owner = owner?.[part];
      if (owner == null) break;
    }
    const key = parts.at(-1)!;
    if (owner == null || !(key in owner)) continue;
    if (typeof owner[key] !== "number") throw Error(`authored binary64 role is not numeric: ${path}`);
    const bytes = new DataView(new ArrayBuffer(8));
    bytes.setFloat64(0, owner[key], false);
    owner[key] = { bits: bytes.getBigUint64(0, false).toString(16).padStart(16, "0") };
  }
  delete expected.targetRegions;
  return { native, expected };
}
