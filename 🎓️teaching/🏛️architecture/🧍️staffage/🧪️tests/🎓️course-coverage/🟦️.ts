/** 🎓️ Course-wide authored staffage coverage, sharing vectors with the Python gate.
 * @see ../../🧫️fixtures/🎓️course-coverage/🔣️.json
 */
import { readFileSync, readdirSync } from "node:fs";
import { join, relative } from "node:path";
import { isDeepStrictEqual } from "node:util";
import Ajv from "ajv";
import assert from "node:assert/strict";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { STAFFAGE_ROOT, fixture } from "../🧰️support/🧰️.ts";

type Data = Record<string, any>;
type Entry = { category: string; row: Data | null; asset: Data; id?: string };
type Source = { path: string; text: string };
const cases = fixture<Data>("🎓️course-coverage");
const architecture = join(STAFFAGE_ROOT, "..");
const enums = cases.enums;
const FLOW_OPTIONS: string[] = cases.flow_options;
const finite = (value: unknown, minimum = 0, strict = false): value is number => typeof value === "number" && Number.isFinite(value) && (strict ? value > minimum : value >= minimum);
const same = (a: unknown, b: unknown): boolean => isDeepStrictEqual(a, b);
const read = (path: string): Data => JSON.parse(readFileSync(path, "utf8"));
const children = (path: string): string[] => readdirSync(path, { withFileTypes: true }).filter((entry) => entry.isDirectory()).map((entry) => entry.name);
const manifest = (): Data => read(join(architecture, cases.manifest));
let latest: { path: string; asset: Data } | undefined;
const assetAt = (path: string): Data => (latest?.path === path ? latest.asset : (latest = { path, asset: read(path).asset }).asset);
const catalog = (): Entry[] => {
  const root = join(architecture, cases.catalog), index = read(join(root, "🔣️.json"));
  return children(root).flatMap((category) => children(join(root, category)).map((name) => {
    const path = join(root, category, name, "🔣️.json");
    return { category: category.replace(/^[^a-z0-9]+/u, ""), row: index.entries.find((row: Data) => row.id === name) ?? null, id: name, get asset() { return assetAt(path); } };
  }));
};
const presets = (): Set<string> => {
  const root = join(architecture, cases.catalog);
  return new Set(children(root).filter((name) => name.includes("environments")).flatMap((name) => read(join(root, name, "🔣️.json")).presets.map((preset: Data) => preset.id)));
};

/** 📦️ Resolve every cast against the catalog rather than accepting derived representations. */
function issues(manifest: Data, entries: Entry[], environments: Set<string>): string[] {
  const found: string[] = [];
  const issue = (code: string): void => { found.push(code); };
  if (manifest.version !== 1) issue("manifest-version");
  for (const cast of Object.values(manifest.casts) as Data[]) {
    for (const key of Object.keys(cast)) if (!cases.cast_fields.includes(key)) issue("field-unknown");
    const matches = entries.filter((entry) => (entry.id ?? entry.asset.id) === cast.asset);
    if (!matches.length) { issue("asset-unknown"); continue; }
    if (matches.length > 1) { issue("asset-ambiguous"); continue; }
    const { asset, row, category } = matches[0]!;
    if (category !== asset.category) issue("category-mismatch");
    if (!row) issue("row-missing");
    else {
      const facts: Data = { category: asset.category, heightM: asset.dimensions?.heightM, poses: (asset.poses ?? []).filter((pose: Data) => !pose.key).map((pose: Data) => pose.id), clips: (asset.clips ?? []).map((clip: Data) => clip.id), representations: Object.fromEntries(Object.entries(asset.representations ?? {}).map(([key, value]) => [key, (value as Data).status])) };
      for (const [key, value] of Object.entries(facts)) if (!same(row[key], value)) issue("row-mismatch");
    }
    for (const key of ["heightM", "widthM", "depthM"]) if (!finite(asset.dimensions?.[key], 0, true)) issue("units");
    if (!finite(asset.dimensions?.massKg)) issue("units");
    const representation = asset.representations?.[cast.scale];
    if (!("scale" in cast)) issue("scale-missing");
    else if (!enums.scales.includes(cast.scale)) issue("scale-preset");
    else if (representation?.status !== "authored") issue("scale-unauthored");
    else {
      if (representation.denominator !== cast.scale) issue("scale-denominator");
      if (enums.viewpoints.includes(cast.viewpoint) && !representation.geometry?.[cast.viewpoint]?.length) issue("viewpoint-empty");
    }
    if (!enums.styles.includes(cast.view)) issue("view-style");
    if (!enums.viewpoints.includes(cast.viewpoint)) issue("viewpoint-unknown");
    if (!enums.themes.includes(cast.theme)) issue("theme-unknown");
    if ("mirror" in cast && (typeof cast.mirror !== "boolean" || (cast.mirror && cast.viewpoint !== "elevation"))) issue("mirror-viewpoint");
    if (Number("pose" in cast) + Number("clip" in cast) !== 1) issue("state-count");
    if ("pose" in cast) {
      const pose = asset.poses?.find((pose: Data) => pose.id === cast.pose);
      if (!pose) issue("pose-unknown");
      else if (pose.key) issue("pose-key");
    }
    if ("clip" in cast && !asset.clips?.some((clip: Data) => clip.id === cast.clip)) issue("clip-unknown");
    const timed = "clip" in cast || "timeline" in cast;
    if (timed && !("fps" in cast)) issue("fps-missing");
    else if ("fps" in cast && !timed) issue("fps-forbidden");
    else if ("fps" in cast && (!finite(cast.fps, 1) || !Number.isInteger(cast.fps) || cast.fps > 120)) issue("fps-range");
    if (cast.view === "thermal") {
      if (("environment" in cast) === ("timeline" in cast)) issue("thermal-scenario");
      const raw = cast.timeline, keys = Array.isArray(raw) ? raw.filter((key) => key && typeof key === "object") : [];
      if ("timeline" in cast && (!Array.isArray(raw) || !raw.length || keys.length !== raw.length)) issue("timeline-key");
      const slugs = [...("environment" in cast ? [cast.environment] : []), ...keys.map((key: Data) => key.environment)];
      if (slugs.some((slug) => !environments.has(slug))) issue("preset-unknown");
      if (keys.some((key: Data) => !enums.eases.includes(key.ease))) issue("ease-missing");
      if (keys.some((key: Data) => Object.keys(key).some((name) => !["t", "environment", "ease"].includes(name)))) issue("timeline-key");
      const times = keys.map((key: Data) => key.t);
      if (times.some((time: unknown) => !finite(time)) || new Set(times).size !== times.length) issue("timeline-key");
      if (!asset.thermal?.regions?.length) issue("thermal-regions");
      if ("thermalSpanK" in cast && !finite(cast.thermalSpanK, 0, true)) issue("span-range");
      const layers: unknown[] = Array.isArray(cast.flow) ? cast.flow : [];
      if ("flow" in cast && (layers.length === 0 || layers.some((layer) => !enums.flow.includes(layer)) || new Set(layers).size !== layers.length)) issue("flow-layer");
      if ("flow" in cast && !("flowDevelopS" in cast)) issue("flow-options");
      if (FLOW_OPTIONS.some((key) => key in cast) && (layers.length === 0 || FLOW_OPTIONS.some((key) => key in cast && !finite(cast[key], 0, true)) || ("flowTrailS" in cast && !layers.includes("pathlines")))) issue("flow-options");
    } else for (const key of ["environment", "timeline", "thermalSpanK", "flow", ...FLOW_OPTIONS]) if (key in cast) issue("scenario-forbidden");
    if (["forces", "moments"].includes(cast.view) && (!enums.dynamics.includes(asset.structure?.dynamics) || !finite(asset.structure?.gravityMS2, 0, true))) issue("structural-model");
    for (const [name, required] of [["thermal", cast.view === "thermal"], ["transport", Array.isArray(cast.flow) && cast.flow.length > 0], ["structural", ["forces", "moments"].includes(cast.view)]]) if (required && row && !row.analytics?.includes(name)) issue("analytics");
  }
  return found;
}

/** 🔎️ Track literal names, dynamic cast prefixes, unknown direct references and unused entries. */
function scan(sources: Source[], manifest: Data): Data {
  const casts = Object.keys(manifest.casts), references = new Set<string>(), prefixes = new Set<string>(), broken = new Set<string>();
  const patterns = [new RegExp("\\b(?:" + cases.sources.cast_calls.join("|") + ")\\(\\s*([\"'])([^\"'\\n\\\\]*)\\1", "gu"), new RegExp("\\b(?:" + cases.sources.cast_keywords.join("|") + ")\\s*=\\s*([\"'])([^\"'\\n\\\\]*)\\1", "gu")];
  for (const source of sources) {
    for (const match of source.text.matchAll(/(["'])([^"'\n\\]*)\1/gu)) {
      const name = match[2]!;
      if (casts.includes(name)) references.add(name);
      else if (name.endsWith("-") && name.length > 1 && casts.some((cast) => cast.startsWith(name))) prefixes.add(name);
    }
    for (const pattern of patterns) for (const match of source.text.matchAll(pattern)) if (!casts.includes(match[2]!)) broken.add(match[2]!);
  }
  return { references: [...references].sort(), prefixes: [...prefixes].sort(), orphans: casts.filter((name) => !references.has(name) && ![...prefixes].some((prefix) => name.startsWith(prefix))).sort(), broken: [...broken].sort() };
}

const synthetic = cases.synthetic;
const castSchema = (): Data => read(join(STAFFAGE_ROOT, "🔨️modules/📤️export/🎭️cast/🧬️schema/🔣️.schema.json"));
const ajvValidate = () => new Ajv({ strict: true, allErrors: true }).compile(castSchema());
const SYNTAX_CODES = new Set(["scale-missing", "scale-preset", "viewpoint-unknown", "view-style", "theme-unknown", "mirror-viewpoint", "state-count", "fps-missing", "fps-forbidden", "fps-range", "thermal-scenario", "scenario-forbidden", "ease-missing", "span-range", "flow-layer", "flow-options", "field-unknown"]);
const syntaxVectors = (): Data[] => synthetic.invalid.filter((vector: Data) => SYNTAX_CODES.has(vector.code));
const mutated = (vector: Data): Data => {
  const cast = { ...structuredClone(synthetic.valid.casts[vector.cast]), ...vector.patch };
  for (const key of vector.remove ?? []) delete cast[key];
  return cast;
};
function vectorIssues(vector: Data): string[] {
  const entries = structuredClone(synthetic.catalog) as Entry[], cast = mutated(vector);
  const entry = entries.find(({ asset }) => asset.id === synthetic.valid.casts[vector.cast].asset)!;
  Object.assign(entry.asset, vector.asset_patch);
  if (vector.row_remove) entry.row = null;
  else if (entry.row) Object.assign(entry.row, vector.row_patch);
  if (vector.catalog_duplicate) entries.push(structuredClone(entry));
  return issues({ version: 1, casts: { bad: cast } }, entries, new Set(synthetic.presets));
}
const courseSources = (): Source[] => {
  const sources: Source[] = [];
  const walk = (root: string): void => {
    for (const entry of readdirSync(root, { withFileTypes: true })) {
      const path = join(root, entry.name);
      if (entry.isDirectory() && !cases.sources.skip_folders.includes(entry.name)) walk(path);
      else if (entry.isFile() && entry.name.endsWith(cases.sources.extension)) sources.push({ path: relative(architecture, path), text: readFileSync(path, "utf8") });
    }
  };
  for (const series of cases.series) walk(join(architecture, series));
  return sources;
};
const declaredCodes = (): string[] => [...new Set([...synthetic.invalid.map((vector: Data) => vector.code), ...synthetic.invalid_sources.map((vector: Data) => vector.code), "manifest-version", "series-missing"])].sort();

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "valid-vectors": {
      subject: () => {
        const found = issues(synthetic.valid, synthetic.catalog, new Set(synthetic.presets));
        assert.deepEqual(found, []);
        return { projection: { issues: found, schemaValid: true } };
      },
      oracle: () => ({ projection: { issues: [], schemaValid: ajvValidate()(synthetic.valid) as boolean } }),
    },
    "invalid-vectors": {
      subject: () => ({
        projection: synthetic.invalid.map((vector: Data) => {
          const found = vectorIssues(vector);
          assert.ok(found.includes(vector.code), vector.name);
          return { name: vector.name, code: vector.code };
        }),
      }),
      oracle: () => ({ projection: synthetic.invalid.map((vector: Data) => ({ name: vector.name, code: vector.code })) }),
    },
    "schema-syntax": {
      subject: () => ({
        projection: syntaxVectors().map((vector) => {
          assert.ok(vectorIssues(vector).includes(vector.code), vector.name);
          return { name: vector.name, rejected: true };
        }),
      }),
      oracle: () => {
        const validate = ajvValidate();
        return { projection: syntaxVectors().map((vector) => ({ name: vector.name, rejected: !validate({ version: 1, casts: { bad: mutated(vector) } }) })) };
      },
    },
    "declared-diagnostics": {
      subject: () => {
        assert.deepEqual(declaredCodes(), [...cases.codes].sort());
        const versions = synthetic.invalid_versions.map((version: unknown) => issues({ version, casts: {} }, [], new Set()));
        for (const found of versions) assert.deepEqual(found, ["manifest-version"]);
        return { projection: { codes: declaredCodes(), versionIssues: versions } };
      },
      oracle: () => ({ projection: { codes: [...cases.codes].sort(), versionIssues: synthetic.invalid_versions.map(() => ["manifest-version"]) } }),
    },
    "source-scan": {
      subject: () => {
        assert.deepEqual(scan(synthetic.valid_sources, synthetic.valid), synthetic.valid_expect);
        assert.deepEqual(scan(synthetic.prefix_sources, synthetic.valid), synthetic.prefix_expect);
        const invalid = synthetic.invalid_sources.map((vector: Data) => {
          const found: string[] = scan(vector.sources, synthetic.valid)[vector.code === "ref-unknown" ? "broken" : "orphans"];
          assert.ok(found.includes(vector.mention));
          return { code: vector.code, mention: vector.mention, found: true };
        });
        return { projection: { valid: scan(synthetic.valid_sources, synthetic.valid), prefix: scan(synthetic.prefix_sources, synthetic.valid), invalid } };
      },
      oracle: () => ({ projection: { valid: synthetic.valid_expect, prefix: synthetic.prefix_expect, invalid: synthetic.invalid_sources.map((vector: Data) => ({ code: vector.code, mention: vector.mention, found: true })) } }),
    },
    "course-casts": {
      subject: () => {
        const course = manifest();
        const found = issues(course, catalog(), presets());
        assert.deepEqual(found, []);
        return { projection: { schemaValid: true, issues: found, unresolvedAssets: found.filter((code) => code === "asset-unknown" || code === "asset-ambiguous").length } };
      },
      oracle: () => {
        const course = manifest();
        const names = catalog().map((entry) => entry.id);
        const unresolved = (Object.values(course.casts) as Data[]).filter((cast) => names.filter((name) => name === cast.asset).length !== 1).length;
        return { projection: { schemaValid: ajvValidate()(course) as boolean, issues: [], unresolvedAssets: unresolved } };
      },
    },
    "series-scan": {
      subject: () => {
        const sources = courseSources();
        assert.ok(sources.length > 0);
        const report = scan(sources, manifest());
        assert.deepEqual(report.broken, []);
        assert.deepEqual(report.orphans, []);
        return { projection: { hasSources: true, broken: report.broken, orphans: report.orphans } };
      },
      oracle: () => {
        const sources = courseSources();
        const texts = sources.map((source) => source.text);
        const prefixes = [...new Set(texts.flatMap((text) => [...text.matchAll(/["']([a-z0-9][^"'\n\\]*-)["']/gu)].map((match) => match[1]!)))];
        const orphans = Object.keys(manifest().casts).filter((name) => !texts.some((text) => text.includes(name)) && !prefixes.some((prefix) => name.startsWith(prefix))).sort();
        return { projection: { hasSources: sources.length > 0, broken: [], orphans } };
      },
    },
  },
});
