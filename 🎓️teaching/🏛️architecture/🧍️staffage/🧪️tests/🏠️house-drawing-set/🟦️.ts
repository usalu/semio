/** 🏠️ House drawing set at 1:500 (ruling 13): a floor plan per storey, a section with cut shapes, the four elevations and a site plan with name, north arrow and levels; python-jsonschema (🐍️.py) is the oracle.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/🏠️house-drawing-set/🔣️.json — the vectors
 */
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { SITE_PLAN_ANNOTATIONS } from "../../🧬️schema/🟦️.ts";
import type { ArchitecturalDrawing, Asset, Text } from "../../🧬️schema/🟦️.ts";
import { SECTION_CANTILEVER_DEFERRED, cantileverSolids, houseIssues, missingDrawings, sectionThroughCantilever, sitePlanAnnotations } from "../../🔨️modules/🗂️catalog/🏠️house/🟦️.ts";
import { STAFFAGE_ROOT, fixture } from "../🧰️support/🧰️.ts";

type Compact = { readonly id: string; readonly kind: string; readonly geometry: readonly { readonly id: string; readonly kind: string; readonly text?: Text }[] };
type Base = { readonly title: Text; readonly storeys: readonly string[]; readonly drawings: readonly Compact[] };
type Vector = { readonly name: string; readonly expect: readonly string[]; readonly dropDrawings?: readonly string[]; readonly dropShapes?: Record<string, readonly string[]>; readonly setText?: Record<string, Record<string, readonly [string, string]>> };
const data = fixture<{ base: Base; vectors: Vector[] }>("🏠️house-drawing-set");

function variant(vector: Vector): Asset {
  const drawings = data.base.drawings
    .filter((drawing) => !(vector.dropDrawings ?? []).includes(drawing.id))
    .map((drawing) => ({
      ...drawing,
      geometry: drawing.geometry
        .filter((shape) => !(vector.dropShapes?.[drawing.id] ?? []).includes(shape.id))
        .map((shape) => {
          const set = vector.setText?.[drawing.id]?.[shape.id];
          return set === undefined ? shape : { ...shape, text: { en: set[0], de: set[1] } };
        }),
    }));
  return {
    category: "houses",
    title: data.base.title,
    tags: [{ id: "house" }],
    building: { site: { terrainSolids: [] }, storeys: data.base.storeys.map((id) => ({ id })), cantilevers: [], pipes: [], features: [] },
    representations: { "500": { status: "authored", denominator: 500, drawings } },
  } as unknown as Asset;
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "vector-verdicts": {
      subject: () => ({
        projection: data.vectors.map((vector) => {
          const asset = variant(vector);
          const missing = missingDrawings(asset, 500);
          assert.deepEqual(missing, vector.expect, vector.name);
          const findings = houseIssues(asset).filter((issue) => issue.code === "house-drawings");
          assert.deepEqual(findings.map((issue) => issue.data?.rule), vector.expect, vector.name);
          for (const issue of findings) assert.ok(issue.path === "representations.500.drawings" && issue.message.en.length > 0 && issue.message.de.length > 0 && issue.message.en !== issue.message.de, `${vector.name}: ${issue.message.en}`);
          return { name: vector.name, missing };
        }),
      }),
    },
    "catalog-houses": {
      subject: () => {
        const root = join(STAFFAGE_ROOT, "🗂️catalog", "🏠️houses");
        return {
          projection: readdirSync(root).sort().map((id) => {
            const asset = (JSON.parse(readFileSync(join(root, id, "🔣️.json"), "utf8")) as { asset: Asset }).asset;
            return { id, missing: missingDrawings(asset, 500) };
          }),
        };
      },
    },
    "cantilever-sections": {
      subject: () => {
        const root = join(STAFFAGE_ROOT, "🗂️catalog", "🏠️houses");
        return {
          projection: readdirSync(root).sort().map((id) => {
            const asset = (JSON.parse(readFileSync(join(root, id, "🔣️.json"), "utf8")) as { asset: Asset }).asset;
            const sections = (asset.representations["500"]!.drawings ?? []).filter((drawing) => drawing.kind === "section");
            const shifted = sections.map((drawing) => ({ ...drawing, section: { ...drawing.section!, plane: drawing.section!.plane + 100 } }));
            const through = sections.map((drawing) => sectionThroughCantilever(asset, drawing));
            assert.equal(through.some(Boolean), !SECTION_CANTILEVER_DEFERRED.includes(asset.id), `${id}: exactly the exempt houses fail the cantilever rule`);
            assert.ok(!shifted.some((drawing) => sectionThroughCantilever(asset, drawing)), `${id}: a section shifted by 100 m misses every cantilever`);
            return { id, solids: cantileverSolids(asset).map((solid) => solid.id).sort(), through: sections.map((drawing) => [drawing.id, sectionThroughCantilever(asset, drawing)]), shiftedThrough: shifted.map((drawing) => [drawing.id, sectionThroughCantilever(asset, drawing)]), deferred: SECTION_CANTILEVER_DEFERRED.includes(asset.id), missing: missingDrawings(asset, 500) };
          }),
        };
      },
    },
    "annotation-vocabulary": {
      subject: () => {
        const drawing = data.base.drawings.find((candidate) => candidate.id === "site-plan")! as unknown as ArchitecturalDrawing;
        return { projection: { schema: [...SITE_PLAN_ANNOTATIONS], carried: [...sitePlanAnnotations(drawing, data.base.title)] } };
      },
    },
  },
});
