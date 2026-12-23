import { parseGeneration3dPreviewCamera as parseEditorCamera } from "../../../../../✏️editor/🎚️config/🚪️io/📝️text/🟦️.ts";
import { parseGeneration3dPreviewCamera as parsePresenceCamera } from "../../../../../✏️editor/👥️presence/🚪️io/📝️text/🟦️.ts";
import { parseGeneration3dViewCamera, parseGeneration3dViewConfig } from "../../../../../👁️viewer/🎚️config/🚪️io/📝️text/🟦️.ts";
import { readFileSync, readdirSync } from "node:fs";
import { resolve } from "node:path";
import { strict as assert } from "node:assert";
import Ajv from "ajv";
import { parseChangeSliderValue } from "../../../../📝️text/🧬️mutations/🎚️change-slider-value/🦠️mutation/🟦️.ts";
import { parseChangeWidgetInput } from "../../../../📝️text/🧬️mutations/🎛️change-widget-input/🦠️mutation/🟦️.ts";
import { parseDragTransforms } from "../../../../📝️text/🧬️mutations/✋️drag-transforms/🦠️mutation/🟦️.ts";
import { parseMoveNodes } from "../../../../📝️text/🧬️mutations/🚚️move-nodes/🦠️mutation/🟦️.ts";
import { parseRotateTransforms } from "../../../../📝️text/🧬️mutations/🔃️rotate-transforms/🦠️mutation/🟦️.ts";
import { parseScaleTransforms } from "../../../../📝️text/🧬️mutations/📏️scale-transforms/🦠️mutation/🟦️.ts";
import { parseGeneration3dStringList, parseGeneration3dPreviewCamera } from "../../../../📝️text/📸️snapshot/🟦️.ts";
import { parseGeneration3dInference } from "../../../../📝️text/💡️inferences/🟦️.ts";
import { binary64Value } from "../../../../../🧬️schema/🟦️.ts";

/** 🚪️ Every gesture leaf's TypeScript twin parser, by wire keyword. */
const PARSERS: Readonly<Record<string, (value: unknown) => unknown>> = {
  "change-slider-value": parseChangeSliderValue,
  "drag-transforms": parseDragTransforms,
  "rotate-transforms": parseRotateTransforms,
  "scale-transforms": parseScaleTransforms,
  "move-nodes": parseMoveNodes,
  "change-widget-input": parseChangeWidgetInput,
};

/** 🚫️ One payload per leaf that breaks a hard bound its JSON Schema states — both the third-party validator and the
 * twin parser must refuse it. */
const OUT_OF_BOUNDS: Readonly<Record<string, Record<string, unknown>>> = {
  "change-slider-value": { mutation: "changeSliderValue", id: "", value: 1 },
  "drag-transforms": { mutation: "dragTransforms", targets: [], dx: 1, dy: 0, dz: 0 },
  "rotate-transforms": { mutation: "rotateTransforms", targets: ["rotate", "rotate"], ax: 0, ay: 0, az: 1, angle: 1 },
  "scale-transforms": { mutation: "scaleTransforms", targets: ["scale"], sx: 0, sy: 1, sz: 1 },
  "move-nodes": { mutation: "moveNodes", ids: ["slider"], dx: 1 },
  "change-widget-input": { mutation: "changeWidgetInput", id: "translate", channel: "", type: "number", value: 1 },
};

/** 🧱️ Removes `ToValue`/`FromValue` trait impls: Rust's orphan rule places a value representation in the crate that owns
 * the type, so only code outside those impls can be native semantics crossing a representation. */
function withoutRepresentationImpls(source: string): string {
  const header = /^impl\b[^{;]*\b(?:ToValue|FromValue)(?:<[^{;]*>)?\s+for\b[^{;]*\{/m;
  let rest = source;
  for (let match = header.exec(rest); match; match = header.exec(rest)) {
    let end = match.index + match[0].length;
    for (let depth = 1; depth > 0 && end < rest.length; end += 1) depth += rest[end] === "{" ? 1 : rest[end] === "}" ? -1 : 0;
    rest = rest.slice(0, match.index) + rest.slice(end);
  }
  return rest;
}

/** 🚫️ What the semantic schema tree must not own, each with the sources it must refuse and admit. Value derives are not
 * listed: the framework bounds (`InferredField::Dependency: ToValue`, the mutation derives) require them on the type.
 * `list_delta!` without `values_only` or `native` additionally derives the DSL record codec. */
const SEMANTIC_BOUNDARY = {
  crossing: {
    violates: (source: string): boolean => /\b(?:ToValue::to_value|FromValue>::from_value|\.to_value\(\))/.test(withoutRepresentationImpls(source)),
    refused: [
      "fn replay(widget: &Widget) { let value = widget.to_value(); }",
      "fn replay(widget: &Widget) { ToValue::to_value(widget); }",
      "impl Widget {\n    fn replay(&self) { self.params.to_value(); }\n}",
      "impl ToValue for Literal {\n    fn to_value(&self) -> DslValue { self.0.to_value() }\n}\nfn replay(literal: &Literal) { literal.to_value(); }",
      "impl<T: ToValue> Replay for Wrapper<T> {\n    fn replay(&self) { self.0.to_value(); }\n}",
    ],
    admitted: ["impl semio_framework_value::ToValue for Literal {\n    fn to_value(&self) -> DslValue { match self { Self::Number(value) => value.to_value() } }\n}"],
  },
  canonicalTree: {
    violates: (source: string): boolean => /\bimpl\b[^{;]*\bArtifactCanonicalJsonTree\s+for\b|fn canonical_tree_/.test(source),
    refused: ["impl protocol::ArtifactCanonicalJsonTree for Widget {}", "fn canonical_tree_node(&self) {}"],
    admitted: ["struct Tree<'a>(&'a dyn ArtifactCanonicalJsonTree);"],
  },
  listCodec: {
    violates: (source: string): boolean => (source.match(/\bprotocol::list_delta!\s*\{[\s\S]*?\n\}/g) ?? []).some(invocation => !/,\s*(?:values_only|native)\s*,?\s*\}/.test(invocation)),
    refused: ["protocol::list_delta! {\n    pub Rows { row: Row, key: id }\n}"],
    admitted: ["protocol::list_delta! {\n    pub Rows { row: Row, key: String = by Keys, values_only }\n}", "protocol::list_delta! {\n    pub Rows { row: Row, key: String = by Keys, native }\n}"],
  },
  admission: {
    violates: (source: string): boolean => /export\s+function\s+parse(?!\w*Id\b)\w+/.test(source),
    refused: ["export function parseGeneration3dSnapshot(value: unknown) {}", "export function parseIdentity(value: unknown) {}"],
    admitted: ["export function parseGraphPortId(id: string) {}"],
  },
} as const;

/** 🧬️ Compares the authored semantic records with independent JSON-schema and protocol-tag oracles, and the twin parsers
 * against the same third-party validator: every corpus record parses to its payload, a forged tag and every
 * out-of-bounds payload are refused by both, every `change-widget-input` literal type is covered, and the payload-intrinsic
 * invariant the schema cannot state (`axis-nonzero`) is declared as `x-semio-invariant` and refused by the parser alone. */
export function assertGeneration3dSemanticWire(): number {
  const root = resolve(import.meta.dir, "../..");
  const read = (path: string) => JSON.parse(readFileSync(resolve(root, path), "utf8"));
  const corpus: { cases: { keyword: string; tag: number; source: string; mutation: Record<string, unknown> }[] } = read("./🧪️tests/🧫️fixtures/🧬️semantic-wire/🔣️.json");
  const ajv = new Ajv({ strict: true, allErrors: true }).addKeyword({ keyword: "x-semio-ui", metaSchema: { type: "object" } }).addKeyword({ keyword: "x-semio-invariant", metaSchema: { type: "array", items: { type: "object" } } }).addKeyword({ keyword: "x-semio-inverse-rows", metaSchema: { type: "object" } });
  assert.equal(corpus.cases.length, 16);
  const tags = new Map([...readFileSync(resolve(root, "📡️.protocol.semio"), "utf8").matchAll(/^record (\S+) tag=(\d+)$/gm)].map(match => [match[1], Number(match[2])]));
  let checks = 0;
  for (const row of corpus.cases) {
    assert.equal(tags.get(row.keyword), row.tag, row.keyword);
    const schema = JSON.parse(readFileSync(resolve(root, "../../../🧬️schema/🧬️mutations", row.source, "🧬️schema/🔣️.json"), "utf8"));
    const validate = ajv.getSchema(schema.$id) ?? ajv.compile(schema);
    assert(validate(row.mutation), JSON.stringify(validate.errors));
    const hostile = { ...row.mutation, mutation: "forged" };
    assert.equal(validate(hostile), false, row.keyword);
    const parse = PARSERS[row.keyword];
    assert(parse, `${row.keyword} has a twin parser`);
    const { mutation: _tag, ...payload } = row.mutation;
    const parsed = parse(row.mutation);
    if (row.keyword === "move-nodes") {
      const moved = parsed as ReturnType<typeof parseMoveNodes>;
      assert.deepEqual({...moved,dx:binary64Value(moved.dx),dy:binary64Value(moved.dy)},payload,`${row.keyword} canonical binary64 values match the independent JSON witness`);
    } else assert.deepEqual(parsed, payload, `${row.keyword} parses to its payload`);
    assert.throws(() => parse(hostile), TypeError, `${row.keyword} refuses a forged tag`);
    const outOfBounds = OUT_OF_BOUNDS[row.keyword];
    assert.equal(validate(outOfBounds), false, `${row.keyword}: Ajv refuses ${JSON.stringify(outOfBounds)}`);
    assert.throws(() => parse(outOfBounds), TypeError, `${row.keyword}: the twin refuses ${JSON.stringify(outOfBounds)}`);
    checks += 5;
  }
  const rotateSchema = JSON.parse(readFileSync(resolve(root, "../../../🧬️schema/🧬️mutations/🔃️rotate-transforms/🧬️schema/🔣️.json"), "utf8"));
  assert.deepEqual(rotateSchema["x-semio-invariant"].map((invariant: { id: string }) => invariant.id), ["axis-nonzero"]);
  const zeroAxis = { mutation: "rotateTransforms", targets: ["rotate"], ax: 0, ay: 0, az: 0, angle: 1 };
  assert.equal((ajv.getSchema(rotateSchema.$id) ?? ajv.compile(rotateSchema))(zeroAxis), true, "draft-07 cannot state axis-nonzero");
  assert.throws(() => parseRotateTransforms(zeroAxis), /axis-nonzero/, "the twin refuses the declared invariant");
  assert.equal(new Set(corpus.cases.map((row) => row.keyword)).size, 6);
  assert.equal(new Set(corpus.cases.map((row) => row.tag)).size, 6);
  assert.deepEqual([...new Set(corpus.cases.filter((row) => row.keyword === "change-widget-input").map((row) => row.mutation.type))], ["number", "text", "boolean", "point", "vector", "plane", "numberList", "textList", "booleanList", "pointList", "vectorList"], "every widget-input type has a vector");
  const admission: { schemas: Record<string, object>; cases: { kind: string; name: string; input: unknown; output?: unknown; reject?: boolean }[] } = read("./🧪️tests/🧫️fixtures/🧬️semantic-wire/🚪️admission.json");
  const projectionAjv = new Ajv({ strict: true, allErrors: true, removeAdditional: true }).addKeyword({ keyword: "x-semio-derived", metaSchema: { type: "boolean" } });
  const inferenceSchema = JSON.parse(readFileSync(resolve(root, "../../../🧬️schema/💡️inferences/🔣️.json"), "utf8"));
  const projectionSchemas = { ...admission.schemas, inference: inferenceSchema };
  const projectionParsers: Record<string, (value: unknown) => unknown> = { "string-list": parseGeneration3dStringList, "preview-camera": parseGeneration3dPreviewCamera, inference: parseGeneration3dInference, "editor-camera": parseEditorCamera, "presence-camera": parsePresenceCamera, "view-camera": parseGeneration3dViewCamera, "view-config": parseGeneration3dViewConfig };
  for (const row of admission.cases) {
    const validate = projectionAjv.compile(projectionSchemas[row.kind as keyof typeof projectionSchemas]);
    const independent = JSON.parse(JSON.stringify(row.input));
    assert.equal(validate(independent), !row.reject, `${row.kind}/${row.name}: independent admission`);
    const parser=projectionParsers[row.kind];assert(parser,"Declared semantic projection parser required");
    if (row.reject) assert.throws(() => parser(row.input), `${row.kind}/${row.name}: native admission`);
    else {
      assert.deepEqual(independent, row.output, `${row.kind}/${row.name}: independent output`);
      assert.deepEqual(parser(row.input), independent, `${row.kind}/${row.name}: native output`);
    }
    checks += row.reject ? 2 : 3;
  }
  const parameters: { dependencies: {type: string; value?: unknown; literal: unknown}[]; cases: { name: string; schema: string; literal: Record<string, unknown>; output: unknown }[] } = read("./🧪️tests/🧫️fixtures/🧬️semantic-wire/🚪️parameters.json");
  const literalSchemas: Record<string, object> = Object.fromEntries(["number", "text", "boolean", "point", "vector"].map(kind => [kind, {
    type: "object", required: ["$schema", ...(kind === "point" || kind === "vector" ? ["x", "y", "z"] : ["value"])],
    properties: { $schema: { const: kind }, ...(kind === "point" || kind === "vector" ? Object.fromEntries(["x", "y", "z"].map(axis => [axis, { type: "number" }])) : { value: { type: kind === "text" ? "string" : kind } }) },
  }]));
  literalSchemas.plane = { type: "object", required: ["$schema", "origin", "normal"], properties: { $schema: { const: "plane" }, origin: literalSchemas.point, normal: literalSchemas.vector } };
  const literalValidators = Object.fromEntries(Object.entries(literalSchemas).map(([kind, schema]) => [kind, ajv.compile(schema)]));
  const independentLiteral = (literal: Record<string, unknown>, schema: string): unknown => {
    if (literal.$schema === "list") {
      const names = Object.keys(literal).filter(key => key !== "$schema");
      if (names.length > 1024 || names.some((key, ordinal) => key !== String(ordinal))) return null;
      const values = names.map(key => independentLiteral(literal[key] as Record<string, unknown>, schema));
      if (schema === "plane" || !literalValidators[schema] || values.some(value => value === null || (value as {type: string}).type !== schema)) return null;
      return { type: `${schema}List`, value: values.map(value => (value as { value: unknown }).value) };
    }
    const actualSchema = typeof literal.$schema === "string" ? literal.$schema : "";
    if (!literalValidators[actualSchema]?.(literal)) return null;
    schema = actualSchema;
    const value = schema === "point" || schema === "vector" ? [literal.x, literal.y, literal.z] : schema === "plane" ? { origin: [((literal.origin as Record<string, unknown>).x), ((literal.origin as Record<string, unknown>).y), ((literal.origin as Record<string, unknown>).z)], normal: [((literal.normal as Record<string, unknown>).x), ((literal.normal as Record<string, unknown>).y), ((literal.normal as Record<string, unknown>).z)] } : literal.value;
    return { type: schema, value };
  };
  for (const row of parameters.cases) {
    assert.deepEqual(independentLiteral(row.literal, row.schema), row.output, `${row.name}: independent native literal witness`);
    checks += 1;
  }
  for (const row of parameters.dependencies) {
    const schema = row.type === "parameters" ? { type: "object" } : row.type === "absent" ? { type: "null" } : { type: "object", required: ["value"], properties: { value: { type: row.type === "text" ? "string" : "number" } }, additionalProperties: false };
    assert(ajv.compile(schema)(row.literal), `${row.type}: independent dependency literal schema`);
    assert.deepEqual(row.literal, row.type === "parameters" ? row.value : row.type === "absent" ? null : { value: row.value }, `${row.type}: independent dependency literal projection`);
    checks += 2;
  }
  for (const [name, law] of Object.entries(SEMANTIC_BOUNDARY)) {
    for (const source of law.refused) assert(law.violates(source), `${name} law admits ${source}`);
    for (const source of law.admitted) assert(!law.violates(source), `${name} law refuses ${source}`);
    checks += law.refused.length + law.admitted.length;
  }
  const semanticRoot = resolve(root, "../../../🧬️schema");
  for (const relative of ["🧬️mutations/🦀️.rs", "🧬️mutations/🎛️change-widget-input/🦀️.rs", "🦀️.rs", "💡️inferences/📐️geometry/🔌️inputs/🦀️.rs", "💡️inferences/📐️geometry/🦀️.rs"]) {
    const source = readFileSync(resolve(semanticRoot, relative), "utf8");
    assert(!SEMANTIC_BOUNDARY.crossing.violates(source), `${relative} crosses a portable representation in native semantics`);
    checks += 1;
  }
  const replaySource = readFileSync(resolve(semanticRoot, "../../../../../🔨️modules/🏠️host/🦀️.rs"), "utf8");
  assert(!replaySource.includes("ToValue::to_value(widget)"), "native retained transform replay crosses a portable widget representation");
  checks += 1;
  const visit = (directory: string, rustOwnership = true): void => {
    for (const entry of readdirSync(directory, { withFileTypes: true })) {
      const path = resolve(directory, entry.name);
      if (entry.isDirectory() && entry.name !== "🧪️tests") visit(path, rustOwnership);
      if (entry.isFile() && entry.name === "🟦️.ts") {
        const source = readFileSync(path, "utf8");
        assert(!SEMANTIC_BOUNDARY.admission.violates(source), `${path} owns portable representation admission`);
        assert(!/export\s*\{[^}]*\}\s*from\s*["'][^"']*🚪️io/.test(source), `${path} reexports an IO-owned codec`);
        checks += 1;
      }
      if (rustOwnership && entry.isFile() && entry.name === "🦀️.rs") {
        const source = readFileSync(path, "utf8");
        assert(!source.includes("fn gumball_widget_json"), `${path} owns the gumball representation helper`);
        assert(!SEMANTIC_BOUNDARY.listCodec.violates(source), `${path} expands a hidden list codec`);
        assert(!SEMANTIC_BOUNDARY.canonicalTree.violates(source), `${path} owns a canonical JSON representation implementation`);
        checks += 3;
      }
    }
  };
  visit(semanticRoot);
  for (const facet of ["👁️viewer/🎚️config", "✏️editor/🎚️config", "✏️editor/👥️presence", "✏️editor/🎭️modes/✏️edit/🪟️windows/👁️preview/🫧️transient"]) visit(resolve(semanticRoot, "..", facet, "🧬️schema"));
  return checks + 8;
}
