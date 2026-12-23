/** 🧪️ Cross-language fixture oracle — every committed `s.wfc.grid2d` vector, replayed by the
 * TypeScript twin and compared against the bytes Rust committed.
 *
 * Vectors are DISCOVERED on disk under `🧫️fixtures/🧬️mutations/<slug>/<case>/`, never transcribed:
 * a vector added to the ticket's own case table must reach this half without anyone editing it.
 * What the TS half actually re-computes is the DIFF APPLY — the one step where a language can
 * disagree about row position — plus the wire vocabularies (mutation tags, direction tokens, media
 * tags) the two schemas are supposed to share.
 */

import { existsSync, readFileSync, readdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "bun:test";
import Ajv from "ajv";
import snapshotSchema from "../../📸️snapshot/🔣️.json";
import mutationSchema from "../../🧬️mutations/🔣️.json";
import diffSchema from "../../🔺️diff/🔣️.json";
import {binary64Value} from "@semio-tech/framework/value/ieee754";
import { fixtureSnapshot, fixtureDiff } from "./🧰️support/🟦️.ts";
import { applyGrid2dDiff, cellId, type Grid2dDiff } from "../../🔺️diff/🟦️.ts";
import { GRID2D_MUTATION_KINDS, type Grid2dMutation } from "../../🧬️mutations/🟦️.ts";
import { WFC_GRID2D_DOCUMENT_SCHEMA, directionOffset, oppositeDirection, type Grid2dSnapshot, type WfcDirection2d } from "../../📸️snapshot/🟦️.ts";

const here = dirname(fileURLToPath(import.meta.url));
const subset = join(here, "../../..");
const vectorsRoot = join(subset, "🧪️tests/🧫️fixtures/🧬️mutations");

interface Outcome {
  status: "applied" | "rejected";
  messages?: { level: string; code: string }[];
}

interface Vector {
  slug: string;
  caseName: string;
  before: Grid2dSnapshot;
  after: Grid2dSnapshot;
  mutation: Grid2dMutation;
  diff: Grid2dDiff;
  outcome: Outcome;
}

const readJson = <T>(path: string): T => JSON.parse(readFileSync(path, "utf8")) as T;
const schemaOptions = { strict: false, formats: { base64: /^(?:[A-Za-z0-9+/]{4})*(?:[A-Za-z0-9+/]{2}==|[A-Za-z0-9+/]{3}=)?$/ } };

/** 🔎 Globs the committed vectors exactly as they are on disk right now. */
function discoverVectors(): Vector[] {
  const vectors: Vector[] = [];
  for (const slug of readdirSync(vectorsRoot).sort()) {
    for (const caseName of readdirSync(join(vectorsRoot, slug)).sort()) {
      const root = join(vectorsRoot, slug, caseName);
      if (!existsSync(join(root, "🦠️mutation/🔣️.json"))) continue;
      vectors.push({
        slug,
        caseName,
        before: fixtureSnapshot(readJson<unknown>(join(root, "📸️snapshot/⬅️before/🔣️.json"))),
        after: fixtureSnapshot(readJson<unknown>(join(root, "📸️snapshot/➡️after/🔣️.json"))),
        mutation: readJson<Grid2dMutation>(join(root, "🦠️mutation/🔣️.json")),
        diff: fixtureDiff(readJson<unknown>(join(root, "🔺️diff/🔣️.json"))),
        outcome: readJson<Outcome>(join(root, "🎯️outcome/🔣️.json")),
      });
    }
  }
  return vectors;
}

/** 🏷️ The PascalCase dispatch tag each kebab-case kind serializes as. */
const tagOf = (kind: string): string => kind.split("-").map((word) => word[0]!.toUpperCase() + word.slice(1)).join("");

const vectors = discoverVectors();

describe("s.wfc.grid2d cross-language fixture oracle", () => {
  it("validates committed native snapshots including solver and symmetry", () => {
    const references = join(process.cwd(), "🧰️framework/🔨️modules/🧬️schema/🗿️artifact-reference");
    const validate = new Ajv(schemaOptions).addSchema(readJson(join(references, "🔣️.json"))).addSchema(readJson(join(references, "🪆️child/🧬️schema/🔣️.json"))).compile(snapshotSchema);
    for (const vector of vectors) for (const side of ["⬅️before", "➡️after"]) {
      const snapshot = readJson(join(vectorsRoot, vector.slug, vector.caseName, "📸️snapshot", side, "🔣️.json"));
      expect(validate(snapshot), JSON.stringify(validate.errors)).toBe(true);
    }
  });

  it("native fixture boundaries construct the owned unsigned64 seed and binary64 words", () => {
    for (const vector of vectors) {
      expect(typeof vector.before.seed).toBe("bigint");
      expect(typeof vector.before.cellWidth.bits).toBe("bigint");
      for (const tile of vector.before.tiles) expect(typeof tile.weight.bits).toBe("bigint");
    }
  });

  it("validates the committed mutations and diffs against the wire schemas", () => {
    const root = join(subset, "🧬️schema/🧬️mutations");
    const references = join(process.cwd(), "🧰️framework/🔨️modules/🧬️schema/🗿️artifact-reference");
    const ajv = new Ajv(schemaOptions)
      .addSchema(readJson(join(references, "🔣️.json")))
      .addSchema(readJson(join(references, "🪆️child/🧬️schema/🔣️.json")))
      .addSchema(snapshotSchema);
    for (const slug of readdirSync(root)) {
      const schema = join(root, slug, "🧬️schema/🔣️.json");
      if (existsSync(schema)) ajv.addSchema(readJson(schema));
    }
    const validateMutation = ajv.compile(mutationSchema);
    const validateDiff = ajv.compile(diffSchema);
    for (const vector of vectors) {
      const fixture = join(vectorsRoot, vector.slug, vector.caseName);
      expect(validateMutation(vector.mutation), JSON.stringify(validateMutation.errors)).toBe(true);
      expect(validateDiff(readJson(join(fixture, "🔺️diff/🔣️.json"))), JSON.stringify(validateDiff.errors)).toBe(true);
    }
  });

  it("discovers one committed vector per declared mutation kind", () => {
    expect(vectors.length).toBeGreaterThanOrEqual(GRID2D_MUTATION_KINDS.length);
    const slugs = new Set(vectors.map((vector) => vector.slug));
    expect(slugs.size).toBe(GRID2D_MUTATION_KINDS.length);
  });

  it("every committed before-snapshot states this artifact's own schema id", () => {
    for (const vector of vectors) expect(vector.before.schema, `${vector.slug}/${vector.caseName}`).toBe(WFC_GRID2D_DOCUMENT_SCHEMA);
  });

  it("every committed mutation carries exactly one known dispatch tag", () => {
    const known = new Set(GRID2D_MUTATION_KINDS.map(tagOf));
    for (const vector of vectors) {
      const tags = Object.keys(vector.mutation as Record<string, unknown>);
      expect(tags.length, `${vector.slug}/${vector.caseName}`).toBe(1);
      expect(known.has(tags[0]!), `${vector.slug}/${vector.caseName}: unknown tag ${tags[0]}`).toBe(true);
    }
  });

  it.each(vectors.map((vector) => [`${vector.slug}/${vector.caseName}`, vector] as const))("%s: the committed diff carries before to after", (_label, vector) => {
    expect(applyGrid2dDiff(vector.before, vector.diff)).toEqual(vector.after);
  });

  it("clearing a tile symmetry restores its canonical before snapshot", () => {
    const vector = vectors.find((item) => item.slug === "🪞️change-tile-symmetry")!;
    const original = vector.diff.tiles.modified[0]!;
    const inverse = { ...vector.diff, tiles: { ...vector.diff.tiles, modified: [{ ...original, patch: { ...original.patch, symmetry: "none" as const } }] } };
    expect(applyGrid2dDiff(vector.after, inverse)).toEqual(vector.before);
  });

  it("an applied vector moves the document and a rejected one leaves it alone", () => {
    for (const vector of vectors) {
      const label = `${vector.slug}/${vector.caseName}`;
      if (vector.outcome.status === "applied") expect(vector.after, label).not.toEqual(vector.before);
      else expect(vector.after, label).toEqual(vector.before);
    }
  });

  it("every rule in every committed vector names a tile the catalogue holds", () => {
    for (const vector of vectors) {
      for (const snapshot of [vector.before, vector.after]) {
        const tiles = new Set(snapshot.tiles.map((tile) => tile.id));
        for (const rule of snapshot.rules) {
          expect(tiles.has(rule.tileAId), `${vector.slug}/${vector.caseName}: ${rule.id}`).toBe(true);
          expect(tiles.has(rule.tileBId), `${vector.slug}/${vector.caseName}: ${rule.id}`).toBe(true);
        }
        for (const pin of snapshot.pinned) expect(tiles.has(pin.tileId), `${vector.slug}/${vector.caseName}: pin ${cellId(pin.x, pin.y)}`).toBe(true);
        for (const restriction of snapshot.restricted ?? []) for (const id of restriction.tileIds) expect(tiles.has(id), `${vector.slug}/${vector.caseName}: restriction ${cellId(restriction.x, restriction.y)}`).toBe(true);
        for (const pin of snapshot.pinned) for (const restriction of snapshot.restricted ?? []) if (restriction.x === pin.x && restriction.y === pin.y) expect(restriction.tileIds, `${vector.slug}/${vector.caseName}: pin ${cellId(pin.x, pin.y)} is allowed`).toContain(pin.tileId);
      }
    }
  });

  it("every committed collection is in its canonical order", () => {
    for (const vector of vectors) {
      for (const snapshot of [vector.before, vector.after]) {
        const label = `${vector.slug}/${vector.caseName}`;
        expect(snapshot.tiles.map((tile) => tile.id), label).toEqual([...snapshot.tiles.map((tile) => tile.id)].sort());
        expect(snapshot.rules.map((rule) => rule.id), label).toEqual([...snapshot.rules.map((rule) => rule.id)].sort());
        for (const cells of [snapshot.pinned, snapshot.masked, snapshot.restricted ?? []]) {
          const keys = cells.map((cell) => [cell.y, cell.x] as const);
          expect(keys, label).toEqual([...keys].sort((left, right) => left[0] - right[0] || left[1] - right[1]));
        }
      }
    }
  });

  it("the direction vocabulary is closed and every direction cancels its own opposite", () => {
    const directions: WfcDirection2d[] = ["LEFT", "RIGHT", "TOP", "BOTTOM"];
    for (const direction of directions) {
      expect(oppositeDirection(oppositeDirection(direction))).toBe(direction);
      const [dx, dy] = directionOffset(direction);
      const [ix, iy] = directionOffset(oppositeDirection(direction));
      expect([dx + ix, dy + iy]).toEqual([0, 0]);
    }
    for (const vector of vectors) {
      for (const rule of vector.before.rules) expect(directions, `${vector.slug}: ${rule.id}`).toContain(rule.direction);
    }
  });

  it("every committed tile media carries a known tag and its own payload", () => {
    for (const vector of vectors) {
      for (const tile of vector.after.tiles) {
        const label = `${vector.slug}/${vector.caseName}: ${tile.id}`;
        expect(binary64Value(tile.weight), label).toBeGreaterThan(0);
        if (tile.media.kind === "bitmap") {
          expect(tile.media.palette.length, label).toBeGreaterThan(0);
          expect(typeof tile.media.pixels, label).toBe("string");
        } else if (tile.media.kind === "vector") {
          expect(Array.isArray(tile.media.paths), label).toBe(true);
        } else {
          expect(tile.media.kind, label).toBe("image");
        }
      }
    }
  });
});
