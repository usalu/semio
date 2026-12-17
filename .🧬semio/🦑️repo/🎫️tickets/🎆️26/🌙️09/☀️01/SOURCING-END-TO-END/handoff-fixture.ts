import { createHash } from "node:crypto";

/** 🧱️ Adds bounded, uncurated stock to a real Save File document for the handoff browser journey. */
export function handoffFixture(document: unknown, count: number) {
  if (!document || typeof document !== "object" || !Number.isInteger(count) || count < 128 || count > 256) throw new Error("invalid handoff fixture");
  const source = document as { catalog?: unknown; stockExtra?: unknown[]; curated?: unknown[] };
  if (!source.catalog || !Array.isArray(source.stockExtra) || !Array.isArray(source.curated)) throw new Error("invalid saved curation document");
  const extras = Array.from({ length: count }, (_, i) => ({ id: `handoff-fixture-${String(i).padStart(3, "0")}`, name: `Handoff Fixture ${String(i).padStart(3, "0")}`, moduleId: "handoff-fixture", typologyPath: ["Fixture", "Box"], availability: 1, geometry: { kind: "box", width: 1, height: 1, depth: 1 } }));
  const ids = new Set(source.stockExtra.map(entry => (entry as { id?: unknown }).id));
  if (extras.some(extra => ids.has(extra.id))) throw new Error("handoff fixture id collision");
  const stockExtra = [...source.stockExtra, ...extras] as Array<{ id: string; name: string; moduleId: string }>;
  const types = stockExtra.map(({ id, name, moduleId }) => ({ id, name, category: moduleId }));
  const childId = `catalog-${createHash("sha256").update(JSON.stringify(types)).digest("hex").slice(0, 16)}`;
  const catalog = source.catalog as { childId: string; target: { artifactId: string; dialect: unknown } };
  if (!catalog.target || typeof catalog.childId !== "string") throw new Error("invalid saved catalog child");
  return { ...source, catalog: { ...catalog, childId, target: { ...catalog.target, artifactId: childId } }, stockExtra };
}
