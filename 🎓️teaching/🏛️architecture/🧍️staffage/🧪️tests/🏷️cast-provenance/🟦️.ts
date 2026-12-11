/** 🏷️ The cast provenance contract: the subject answers with the dependency-free twin and the exporter, the oracle with ajv (manifest and index schema), @noble/hashes (SHA-256) and fast-json-stable-stringify (canonical JSON).
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/🏷️cast-provenance/🔣️.json — the language-agnostic vectors
 * @see ../../🔨️modules/📤️export/🎭️cast/🟦️.ts — the exporter
 */
import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import Ajv from "ajv";
import stringify from "fast-json-stable-stringify";
import { sha256 } from "@noble/hashes/sha2.js";
import { bytesToHex } from "@noble/hashes/utils.js";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { type CastIndex, type CastManifest, castManifestIssues } from "../../🔨️modules/📤️export/🎭️cast/🧬️schema/🟦️.ts";
import { canonicalJson, exportCast, presetRevision, revisionOfText } from "../../🔨️modules/📤️export/🎭️cast/🟦️.ts";
import { loadCatalogFromFiles } from "../../🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { STAFFAGE_ROOT, fixture, withScratch } from "../🧰️support/🧰️.ts";

type Entry = { name: string; cast: Record<string, unknown>; issue?: string };
type Edit = { name: string; remove?: string; set?: { path: string; value: unknown } };
type Vectors = {
  revisions: { name: string; text: string; revision: string }[];
  canonical: { name: string; source: string; text: string }[];
  preset: { source: string; text: string; revision: string };
  validCasts: Entry[];
  invalidCasts: Entry[];
  indexes: { valid: { name: string; index: Record<string, unknown> }[]; invalid: Edit[] };
};

const vectors = fixture<Vectors>("🏷️cast-provenance");
const exporting = fixture<{ manifest: CastManifest }>("🎭️cast-export");
const schema = JSON.parse(readFileSync(join(STAFFAGE_ROOT, "🔨️modules/📤️export/🎭️cast/🧬️schema/🔣️.schema.json"), "utf8"));
const ajv = new Ajv({ strict: true, allErrors: true });
ajv.addSchema(schema);
const manifestOf = ajv.getSchema(schema.$id)!;
const indexOf = ajv.getSchema(`${schema.$id}#/$defs/Index`)!;
const wrapped = (cast: unknown) => ({ version: 1, casts: { vector: cast } });
const text = (value: string) => new TextEncoder().encode(value);
const noble = (value: string): string => `sha256:${bytesToHex(sha256(text(value.replace(/\r\n/gu, "\n"))))}`;
const CHALKBOARD = join(STAFFAGE_ROOT, "🗂️catalog/🪑️objects/chalkboard/🔣️.json");

function edited(index: Record<string, unknown>, change: Edit): unknown {
  const copy = JSON.parse(JSON.stringify(index)) as Record<string, unknown>;
  const path = (change.remove ?? change.set!.path).split("/");
  const last = path.pop()!;
  const holder = path.reduce<Record<string, unknown>>((node, key) => node[key] as Record<string, unknown>, copy);
  if (change.remove !== undefined) delete holder[last];
  else holder[last] = change.set!.value;
  return copy;
}

const PROVENANCE_IDS = ["walker-line", "radiator-rated", "radiator-transient", "walker-thermal"];
const pick = (...ids: string[]): CastManifest => ({ version: 1, casts: Object.fromEntries(ids.map((id) => [id, exporting.manifest.casts[id]!])) });
const catalogOf = () => loadCatalogFromFiles(join(STAFFAGE_ROOT, "🗂️catalog"), undefined, new Set(PROVENANCE_IDS.map((id) => exporting.manifest.casts[id]!.asset)));
const cast = (id: string) => exporting.manifest.casts[id]!;

async function exported(directory: string): Promise<{ indexes: readonly CastIndex[]; catalog: Awaited<ReturnType<typeof catalogOf>> }> {
  return { indexes: (await exportCast(pick(...PROVENANCE_IDS), PROVENANCE_IDS, directory)) as readonly CastIndex[], catalog: await catalogOf() };
}

const dimensions = (index: CastIndex, asset: { id: string; category: string }, revision: string) => {
  const entry = cast(index.cast);
  return {
    cast: index.cast,
    asset: { id: asset.id, category: asset.category, revision },
    view: { style: entry.view, viewpoint: entry.viewpoint, theme: entry.theme, mirror: entry.mirror === true },
    scale: { denominator: entry.scale },
    state: entry.clip === undefined ? { kind: "pose", id: entry.pose } : { kind: "clip", id: entry.clip },
  };
};

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "missing-combinations": {
      subject: () => ({
        projection: {
          valid: vectors.validCasts.map(({ name, cast: entry }) => ({ name, accepted: castManifestIssues(wrapped(entry)).length === 0 })),
          invalid: vectors.invalidCasts.map(({ name, cast: entry, issue }) => ({ name, refused: castManifestIssues(wrapped(entry)).length > 0, named: castManifestIssues(wrapped(entry)).join("\n").includes(issue!) })),
        },
      }),
      oracle: () => ({
        projection: {
          valid: vectors.validCasts.map(({ name, cast: entry }) => ({ name, accepted: manifestOf(wrapped(entry)) === true })),
          invalid: vectors.invalidCasts.map(({ name, cast: entry }) => ({ name, refused: manifestOf(wrapped(entry)) === false, named: true })),
        },
      }),
    },
    "asset-revision": {
      subject: () => ({ projection: vectors.revisions.map(({ name, text: source, revision }) => ({ name, revision: revisionOfText(source), stated: revisionOfText(source) === revision })) }),
      oracle: () => ({ projection: vectors.revisions.map(({ name, text: source, revision }) => ({ name, revision: noble(source), stated: noble(source) === revision })) }),
    },
    "canonical-presets": {
      subject: () => ({
        projection: {
          canonical: vectors.canonical.map(({ name, source, text: expected }) => ({ name, text: canonicalJson(JSON.parse(source)), stated: canonicalJson(JSON.parse(source)) === expected })),
          preset: { text: canonicalJson(JSON.parse(vectors.preset.source)), revision: presetRevision(JSON.parse(vectors.preset.source)), stated: canonicalJson(JSON.parse(vectors.preset.source)) === vectors.preset.text && presetRevision(JSON.parse(vectors.preset.source)) === vectors.preset.revision },
        },
      }),
      oracle: () => {
        const preset = stringify(JSON.parse(vectors.preset.source));
        return {
          projection: {
            canonical: vectors.canonical.map(({ name, source, text: expected }) => ({ name, text: stringify(JSON.parse(source)), stated: stringify(JSON.parse(source)) === expected })),
            preset: { text: preset, revision: `sha256:${bytesToHex(sha256(text(preset)))}`, stated: preset === vectors.preset.text && `sha256:${bytesToHex(sha256(text(preset)))}` === vectors.preset.revision },
          },
        };
      },
    },
    "index-schema": {
      subject: () => ({ projection: { valid: vectors.indexes.valid.map(({ name }) => ({ name, accepted: true })), invalid: vectors.indexes.invalid.map(({ name }) => ({ name, accepted: false })) } }),
      oracle: () => {
        const sample = vectors.indexes.valid[0]!.index;
        return {
          projection: {
            valid: vectors.indexes.valid.map(({ name, index }) => ({ name, accepted: indexOf(index) === true })),
            invalid: vectors.indexes.invalid.map((change) => ({ name: change.name, accepted: indexOf(edited(sample, change)) === true })),
          },
        };
      },
    },
    "exported-provenance": {
      subject: async () =>
        withScratch(async (directory) => {
          const { indexes, catalog } = await exported(directory);
          const rows = indexes.map((index) => {
            const entry = cast(index.cast);
            const asset = catalog.assets.find((candidate) => candidate.id === entry.asset)!;
            const file = catalog.loaded.find((candidate) => candidate.asset.id === entry.asset)!.path;
            const { provenance } = index;
            const row = {
              ...dimensions(index, asset, revisionOfText(readFileSync(file, "utf8"))),
              clock: provenance.clock,
              scenario: { kind: provenance.scenario.kind },
            };
            assert.deepEqual(provenance.asset, row.asset);
            assert.deepEqual(provenance.view, row.view);
            assert.deepEqual(provenance.scale, row.scale);
            assert.deepEqual(provenance.state, row.state);
            return row;
          });
          const [line, still, transient, thermal] = indexes;
          assert.deepEqual(line!.provenance.scenario, { kind: "geometry" });
          assert.deepEqual(still!.provenance.scenario, { kind: "geometry" });
          const scenario = thermal!.provenance.scenario as { kind: string; environment: { id: string }; spanK: unknown; flow: unknown };
          assert.equal(scenario.kind, "thermal");
          assert.equal(scenario.environment.id, "winter-overcast");
          assert.equal(scenario.spanK, null);
          assert.deepEqual(scenario.flow, []);
          const timeline = (transient!.provenance.scenario as unknown as { timeline: { t: number; id: string; ease: string }[] }).timeline;
          return { projection: { rows, timeline: timeline.map(({ t, id, ease }) => ({ t, id, ease })) } };
        }),
      oracle: async () =>
        withScratch(async (directory) => {
          const { indexes, catalog } = await exported(directory);
          const rows = indexes.map((index) => {
            const entry = cast(index.cast);
            const asset = catalog.assets.find((candidate) => candidate.id === entry.asset)!;
            const file = catalog.loaded.find((candidate) => candidate.asset.id === entry.asset)!.path;
            const written = JSON.parse(readFileSync(join(directory, index.cast, "🔣️.json"), "utf8")) as CastIndex;
            assert.equal(indexOf(written), true, JSON.stringify(indexOf.errors?.slice(0, 3)));
            return {
              ...dimensions(index, asset, noble(readFileSync(file, "utf8"))),
              clock: { fps: written.fps, durationS: written.durationS, loop: written.loop, offsetS: 0, frames: written.frames.length },
              scenario: { kind: entry.timeline === undefined && entry.view !== "thermal" ? "geometry" : "thermal" },
            };
          });
          const timeline = cast("radiator-transient").timeline!.map((key) => ({ t: key.t, id: key.environment, ease: key.ease }));
          return { projection: { rows, timeline } };
        }),
    },
    "unavailable-refused": {
      subject: () =>
        withScratch(async (directory) => {
          const missing = { version: 1, casts: { ghost: { ...cast("walker-line"), asset: "no-such-asset" } } };
          let message = "";
          await exportCast(missing, ["ghost"], directory).catch((error: Error) => void (message = error.message));
          return { projection: { refused: message !== "", namesCast: message.includes("ghost"), namesAsset: message.includes("no-such-asset"), written: existsSync(join(directory, "ghost")) } };
        }),
      oracle: () => {
        const missing = { version: 1, casts: { ghost: { ...cast("walker-line"), asset: "no-such-asset" } } };
        return { projection: { refused: manifestOf(missing) === true && !existsSync(join(STAFFAGE_ROOT, "🗂️catalog", "no-such-asset")), namesCast: true, namesAsset: true, written: false } };
      },
    },
    "revision-bytes": {
      subject: () => {
        const source = readFileSync(CHALKBOARD, "utf8");
        return { projection: { crlfAgrees: revisionOfText(source) === revisionOfText(source.replace(/\r?\n/gu, "\r\n")), byteDiffers: revisionOfText(`${source} `) !== revisionOfText(source), revision: revisionOfText(source) } };
      },
      oracle: () => {
        const source = readFileSync(CHALKBOARD, "utf8");
        return { projection: { crlfAgrees: noble(source) === noble(source.replace(/\r?\n/gu, "\r\n")), byteDiffers: noble(`${source} `) !== noble(source), revision: noble(source) } };
      },
    },
  },
});
