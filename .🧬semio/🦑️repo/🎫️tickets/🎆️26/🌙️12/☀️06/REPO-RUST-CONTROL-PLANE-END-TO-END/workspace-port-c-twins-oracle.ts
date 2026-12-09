import { mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, relative } from "node:path";
const base = "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🧬️schema/🧬️twin-projection";
const { runTwins, renderTwinReport, annotateLeaves, parseTwinArguments } = await import(`${base}/🟦️.ts`);
const { TWIN_FILE } = await import(`${base}/🧩️model/🟦️.ts`);
const { DIALECT_DIRECTORY } = await import(`${base}/🧭️dialect/🟦️.ts`);
const out = process.argv[2];
const J = (value: unknown, compact = false): string => (compact ? JSON.stringify(value) + "\n" : JSON.stringify(value, null, 2) + "\n");
const TS = TWIN_FILE.typescript, RS = TWIN_FILE.rust, PB = TWIN_FILE.protobuf, GQL = TWIN_FILE.graphql;
const SCHEMA = "🔣️.json";
const STALE = "stale\n";
const dialect = {
  dialect: "semio.schema-twins.dialect/v1",
  typescript: { contractModule: "@x/contract", readerPrefix: "wire", readerType: "WireReader", jsonType: "WireJson", generatedBy: "repo schema twins generate", recordPrefix: "^(?:En|Din)\\d*" },
  facets: { "🧬️schema": { emoji: "🧬️", summary: "the artifact document" }, "📸️snapshot": { emoji: "📸️", summary: "the persisted snapshot" }, "📝️text": { emoji: "📝️", summary: "the text form" }, "🧬️mutations": { emoji: "🧺️", summary: "the mutation aggregate" } },
  leaf: { summary: "the leaf payload" },
};
const D = "$schema";
const meta = { [D]: "http://json-schema.org/draft-07/schema#" };
const id = (path: string) => `https://x.test/s/${path}/artifact.json`;
type Files = Record<string, string>;
const dialectFile = (extra: object = {}, dir = "fam"): Files => ({ [`${dir}/${DIALECT_DIRECTORY}/${SCHEMA}`]: J({ ...dialect, ...extra }) });
const mod = (dir: string, schema: object, twins: string[] = [TS], compact = false): Files => ({ [`${dir}/${SCHEMA}`]: J({ ...meta, ...schema }, compact), ...Object.fromEntries(twins.map((twin) => [`${dir}/${twin}`, STALE])) });
type Step = string[] | { write: Files } | { derive: (read: (path: string) => string) => Files };
const cases: { name: string; files: Files; steps: Step[] }[] = [];
const add = (name: string, files: Files, steps: Step[]) => cases.push({ name, files, steps });
const ALL = [["check", "--under", "fam", "--strict", "--explain"], ["generate", "--under", "fam"], ["check", "--under", "fam", "--strict"]];

add("ts-shapes", { ...dialectFile(), ...mod("fam/🧬️schema/a", {
  $id: id("fam/a"), title: "En1Root", "x-semio-twin": { emoji: "🧩️", summary: "the shape zoo" },
  type: "object", additionalProperties: false, required: ["s", "b", "n", "i", "arr", "obj", "ref"],
  properties: {
    s: { type: "string" }, b: { type: "boolean" }, n: { type: "number", minimum: 0, maximum: 1.5, exclusiveMinimum: -1, exclusiveMaximum: 2 }, i: { type: "integer", minimum: 0 },
    nul: { type: ["string", "null"] }, any: { anyOf: [{ type: "number" }, { type: "null" }] }, multi: { type: ["string", "number"] }, nothing: { type: "null" },
    en: { enum: ["a", "b", 3, null] }, k: { const: "fixed" }, k2: { const: 7 },
    arr: { type: "array", items: { type: "string" }, minItems: 1, maxItems: 4 }, arr2: { type: "array", items: { type: "integer" }, minItems: 2 }, arr3: { type: "array" }, arr4: { type: "array", items: { type: ["string", "null"] }, maxItems: 9 },
    map: { type: "object", additionalProperties: { type: "integer" } }, map2: { type: "object" }, map3: { type: "object", additionalProperties: true },
    obj: { type: "object", properties: { x: { type: "string" }, y: { type: "integer" } }, required: ["x"] }, empty: { type: "object", properties: {} },
    ref: { $ref: "#/$defs/Local" }, ref2: { $ref: "#/definitions/Old" }, ptr: { $ref: "#/properties/s" }, rootref: { $ref: "#" },
    "a-b": { type: "string", "x-semio-twin": { emoji: "🔤️" }, "x-semio-state": "ephemeral" }, "1x": { type: "string", "x-semio-state": "persisted" }, [D]: { type: "string" },
    nested: { type: "object", properties: { deep: { type: "array", items: { type: "object", properties: { z: { type: "boolean" } } } } } },
    unknownType: { description: "no type at all" },
  },
  $defs: { Local: { type: "object", properties: { v: { type: "string" } }, required: ["v"] }, Alias: { type: "string", enum: ["p", "q"] }, "x-semio-twin": { name: "x" }, Named: { type: "string", "x-semio-twin": { name: "RenamedNamed" } }, Withheld: { type: "string", "x-semio-formats": ["🛰️protobuf"] }, Kept: { type: "string", "x-semio-formats": ["🟦️typescript"] } },
  definitions: { Old: { type: "number" }, Tuple: { type: "array", items: [{ type: "string" }] } },
}, [TS, PB, GQL, RS]) }, ALL);

add("ts-refs-cross-module", { ...dialectFile(), ...mod("fam/🧬️schema/a", { $id: id("fam/a"), title: "Din2Alpha", type: "object", properties: { b: { $ref: id("fam/b") }, c: { $ref: `${id("fam/b")}#/$defs/Item` }, d: { $ref: `${id("fam/b")}#/properties/p` }, e: { type: "array", items: { $ref: `${id("fam/b")}#/$defs/Item` } } } }), ...mod("fam/🧬️schema/b", { $id: id("fam/b"), title: "Din2Beta", type: "object", properties: { p: { type: "string" } }, $defs: { Item: { type: "object", properties: { q: { type: "integer" } } }, Hidden: { type: "string", "x-semio-formats": ["🛰️protobuf"] } } })}, ALL);
add("ts-unresolved-reference", { ...dialectFile(), ...mod("fam/🧬️schema/c", { $id: id("fam/c"), title: "Din2Gamma", type: "object", properties: { gone: { $ref: "https://x.test/missing.json" } } }) }, ALL);

add("ts-unresolved-pointer", { ...dialectFile(), ...mod("fam/🧬️schema/a", { $id: id("fam/a"), title: "A", type: "object", properties: { q: { $ref: "#/properties/nope" } } }) }, ALL);
add("ts-unsupported-type", { ...dialectFile(), ...mod("fam/🧬️schema/a", { $id: id("fam/a"), title: "A", type: "object", properties: { q: { type: "weird" } } }) }, ALL);

add("ts-unions", { ...dialectFile(), ...mod("fam/🧬️schema/a", { $id: id("fam/a"), title: "Un", oneOf: [{ type: "object", properties: { first: { $ref: "#/$defs/F" } } }, { type: "object", properties: { second: { $ref: "#/$defs/S" } } }], $defs: { F: { type: "object", properties: { f: { type: "string" } } }, S: { type: "string" }, U: { anyOf: [{ type: "string" }, { type: "integer" }, { $ref: "#/$defs/F" }] }, N: { oneOf: [{ $ref: "#/$defs/F" }, { type: "null" }] }, N2: { anyOf: [{ type: "array", items: { type: "string" } }, { type: "null" }] }, O: { oneOf: [] }, T: { oneOf: [{ type: "string" }, { type: "null" }, { type: "null" }] } } }) }, ALL);

const leaf = (dir: string, kind: string, title: string, extra: object = {}): Files => ({
  [`fam/🧬️mutations/${dir}/${SCHEMA}`]: J({ semanticKind: kind, emoji: "➕️", aggregateVariant: dir }), [`fam/🧬️mutations/${dir}/${RS}`]: `pub struct Other;\n`,
  ...mod(`fam/🧬️mutations/${dir}/🧬️schema`, { $id: id(`fam/${dir}`), title, type: "object", required: ["mutation", "name"], properties: { mutation: { const: dir }, name: { type: "string" }, count: { type: "integer", minimum: 0, maximum: 200 } }, ...extra }, [TS, PB, GQL]),
});
add("ts-leaf-aggregate", { ...dialectFile(), ...leaf("add", "AddThing", "AddThingPayload"), ...leaf("drop", "DropThing", "DropThingPayload"), ...mod("fam/🧬️mutations/🧬️schema", { $id: id("fam/mutations"), title: "Mutation", oneOf: [{ $ref: id("fam/add") }, { $ref: id("fam/drop") }] }, [TS, PB, GQL]), ...mod("fam/🧬️mutations/🧬️schema/sub", { $id: id("fam/sub"), title: "Tagged", oneOf: [{ type: "object", properties: { add: { $ref: id("fam/add") } } }, { type: "object", properties: { drop: { $ref: id("fam/drop") } } }] }, [TS, PB, GQL]) }, ALL);

add("ts-contract-file-and-lanes", { ...dialectFile({ typescript: { ...dialect.typescript, contractFile: "../🧬️contract/🟦️.ts" } }, "fam/inner"), [`fam/inner/🧬️contract/${TS}`]: "export {};\n", ...mod("fam/inner/🧬️schema/📸️snapshot", { $id: id("fam/s"), title: "Snap", type: "object", properties: { v: { type: "string" } } }), ...mod("fam/inner/📝️text/g", { $id: id("fam/t"), title: "Txt", type: "object", properties: { v: { type: "string" } } }), ...mod("fam/inner/zeta/y/🧬️schema", { $id: id("fam/z"), title: "Zed", type: "object", properties: { v: { $ref: id("fam/s") } } }) }, [["check", "--under", "fam", "--strict"], ["generate", "--under", "fam"], ["check", "--under", "fam", "--strict"]]);

add("proto-graphql", { ...dialectFile(), ...mod("fam/🧬️schema/p", {
  $id: id("fam/p"), title: "PRoot", type: "object", required: ["name", "rows", "ref"],
  properties: {
    name: { type: "string" }, flag: { type: "boolean" }, ratio: { type: "number" }, small: { type: "integer", minimum: 0, maximum: 200 }, big: { type: "integer", minimum: 0 }, signed: { type: "integer" }, f32: { type: "integer", format: "int32" }, u64: { type: "integer", format: "uint64" },
    opt: { type: ["string", "null"], "x-semio-state": "ephemeral" }, optNum: { anyOf: [{ type: "number" }, { type: "null" }] }, optInt: { type: ["integer", "null"], minimum: 0 }, optEnum: { oneOf: [{ enum: ["a", "b"] }, { type: "null" }] }, optRef: { anyOf: [{ $ref: "#/$defs/Thing" }, { type: "null" }] }, optArr: { type: ["array", "null"], items: { type: "string" } },
    rows: { type: "array", items: { type: "object", properties: { a: { type: "string" }, b: { type: "array", items: { type: "integer" } } } } }, nums: { type: "array", items: { type: "number" } }, nested: { type: "array", items: { type: "array", items: { type: "string" } } }, nullItems: { type: "array", items: { type: ["string", "null"] } }, tuple: { type: "array", items: [{ type: "string" }] }, loose: { type: "array" },
    dict: { type: "object", additionalProperties: { type: "string" } }, dict2: { type: "object", additionalProperties: { type: "object", properties: { k: { type: "string" } } } }, dict3: { type: "object", additionalProperties: true }, dict4: { type: "object", additionalProperties: { type: ["string", "null"] } },
    ref: { $ref: "#/$defs/Thing" }, badref: { $ref: "other.json#/not-an-export" }, un: { anyOf: [{ type: "string" }, { type: "integer" }] }, anything: { description: "free" },
    obj: { type: "object", properties: { inner: { type: "object", properties: { leaf: { type: "boolean" } } }, "a-b": { type: "string" }, "2d": { type: "integer" } } },
    "weird name": { type: "string" }, CamelCase: { type: "string" }, "0": { type: "string" },
    st: { type: "string", enum: ["x", "y"] }, k: { const: "only" }, kn: { const: 4 }, mix: { enum: [1, 2.5] },
  },
  $defs: { Thing: { type: "object", properties: { id: { type: "string" } } }, Color: { type: "string", enum: ["red", "hot-pink", "Dark_blue"] }, Plain: { type: "string", enum: ["a b", "c"] }, Dup: { type: "string", enum: ["a-b", "a_b"] }, Num: { type: "integer", minimum: 0, maximum: 4294967295 }, Many: { type: "array", items: { type: "string" } }, Dict: { type: "object", additionalProperties: { type: "integer" } }, Free: {}, Nested: { type: "object", properties: { x: { type: "object", properties: { PRootX: { type: "string" } } } } }, OnlyTs: { type: "string", "x-semio-formats": ["🟦️typescript"] }, Weird: { type: "object", properties: { "!": { type: "string" }, "?": { type: "string" } } }, Empty: { type: "object", properties: {} } },
}, [PB, GQL]) }, ALL);

add("proto-graphql-aggregate-states", { ...dialectFile(), ...leaf("add", "AddThing", "AddThingPayload", { properties: { mutation: { const: "add" }, name: { type: "string", "x-semio-state": "persisted" }, opt: { type: ["integer", "null"], minimum: 0, "x-semio-state": "ephemeral" }, $schema: { type: "string" } } }), ...mod("fam/🧬️mutations/🧬️schema", { $id: id("fam/mutations"), title: "Mutation", oneOf: [{ $ref: id("fam/add") }] }, [PB, GQL]) }, ALL);

const struct = (name: string, fields: string[]) => `pub struct ${name} {\n${fields.map((f) => `    ${f}`).join("\n")}\n}`;
add("rust-leaf", { ...dialectFile(), ...leaf("add", "AddThing", "AddThingPayload"), [`fam/🧬️mutations/add/${RS}`]: `use x;\n\n#[derive(Old)]\n${struct("AddThingPayload", ["pub stale: bool,"])}\n\nimpl AddThingPayload { fn f() {} }\n`, ...leaf("two", "Two", "TwoPayload", { properties: { mutation: { const: "two" }, a: { type: "string", "x-semio-rust": { doc: ["Docs here", "", "more"], attributes: ["#[serde(skip)]"], name: "renamed", type: "crate::Kind" } }, b: { type: ["array", "null"], items: { type: "number" } }, c: { type: "object", additionalProperties: { type: "integer", minimum: 0, maximum: 70000 } }, d: { $ref: "#/$defs/Rec" }, fl: { type: "number", format: "float" }, big: { type: "integer", minimum: 0, maximum: 5000000000 }, u: { type: "integer", minimum: 0 }, ok: { type: "boolean", "x-semio-state": "ephemeral", "x-semio-dsl": { unit: "m", table: true, off: false } }, ar: { type: "array", items: { type: ["string", "null"] } } }, required: ["a", "b", "c", "d", "ok"], $defs: { Rec: { type: "object", "x-semio-rust": { name: "Renamed" } } }, "x-semio-rust": { derive: ["Clone", "Debug"] } }), [`fam/🧬️mutations/two/${RS}`]: `${struct("TwoPayload", ["pub old: bool,"])}\n`, ...leaf("three", "Three", "ThreePayload", { properties: { mutation: { const: "three" }, e: { type: "string", enum: ["x"] } } }), [`fam/🧬️mutations/three/${RS}`]: `${struct("ThreePayload", ["pub kept: bool,"])}\n`, ...leaf("four", "Four", "FourPayload"), [`fam/🧬️mutations/four/${RS}`]: `// no struct here\n` }, [...ALL, ["check", "--under", "fam", "--only", "rust"], ["generate", "--under", "fam", "--only", "rust"], { derive: (read) => { const path = "fam/🧬️mutations/two/🦀️.rs"; const lines = read(path).split("\n"); const at = lines.findIndex((line) => line.startsWith("#[canonical_json")); [lines[at], lines[at + 1]] = [lines[at + 1]!, lines[at]!]; return { [path]: lines.join("\n") }; } }, ["check", "--under", "fam", "--only", "rust", "--strict", "--explain"], ["check", "--under", "fam", "--only", "rust"]]);

const rec = (extra: object): object => ({ $id: id("fam/r"), title: "RecRoot", type: "object", ...extra });
add("rust-records", { ...dialectFile(),
  ...mod("fam/🧬️schema/r", rec({ "x-semio-rust": { derive: ["Clone", "Debug"], doc: ["The root", "second"], attributes: ["#[serde(deny_unknown_fields)]"], artifactSchema: "https://x.test/r" }, "x-semio-dsl": { keyword: "root", layout: "block" }, required: ["a"], properties: { a: { type: "string", "x-semio-rust": { doc: ["Field doc"], name: "alpha" } }, b: { type: "array", items: { $ref: "#/$defs/Row" } }, c: { type: "integer", "x-semio-state": "persisted", "x-semio-dsl": { statements: "yes" } } }, $defs: { Row: { type: "object", "x-semio-rust": { derive: ["Clone"] }, required: ["id"], properties: { id: { type: "string" }, n: { anyOf: [{ type: "integer", minimum: 0, maximum: 9 }, { type: "null" }] } } }, Moved: { type: "object", "x-semio-rust": { derive: ["Clone"], file: "🧱️rows/🦀️.rs" }, properties: { m: { type: "boolean" } } }, Plain: { type: "object", properties: { z: { type: "string" } } } } }), [TS, RS]),
  "fam/🧬️schema/r/🧱️rows/🦀️.rs": "// rows\npub struct Keep;\n", "fam/🧬️schema/r/🦀️.rs": `pub struct Before;\n\n#[derive(Stale)]\n${struct("Row", ["pub old: bool,"])}\n\nimpl Row {}\n`,
  ...mod("fam/🧬️schema/📸️snapshot/s", { $id: id("fam/s"), title: "SnapRoot", type: "object", "x-semio-rust": { derive: ["Clone", "Default"] }, properties: { a: { type: "string" } } }, [RS]),
  ...mod("fam/🧬️schema/bad/escape", { $id: id("fam/e"), title: "Esc", type: "object", "x-semio-rust": { derive: ["Clone"], file: "../🦀️.rs" }, properties: { a: { type: "string" } } }, [RS]),
  ...mod("fam/🧬️schema/bad/untyped", { $id: id("fam/u"), title: "Untyped", type: "object", "x-semio-rust": { derive: ["Clone"] }, properties: { a: { type: "string", enum: ["x"] } } }, [RS]),
  ...mod("fam/🧬️schema/bad/missing", { $id: id("fam/m"), title: "Missing", type: "object", "x-semio-rust": { derive: ["Clone"], file: "nowhere/🦀️.rs" }, properties: { a: { type: "string" } } }, [RS]),
}, [...ALL, ["check", "--under", "fam", "--strict"]]);

add("owned-elsewhere", { ...dialectFile(), ...mod("fam/🧬️schema/a", { $id: id("fam/a"), title: "A", type: "object", properties: { v: { type: "string" } } }, [TS]), "fam/🧬️schema/a/🦀️.rs": "// 🤖️ Generated by surface-schema\n", ...mod("fam/🎚️config/c", { $id: id("fam/c"), title: "C", type: "object", properties: { v: { type: "string" } } }, [TS]), ...mod("fam/👥️presence", { $id: id("fam/p"), title: "P", type: "object", properties: { v: { type: "string" } } }, [TS]), ...mod("fam/🧬️schema/b", { $id: id("fam/b"), title: "B", type: "object", properties: { v: { type: "string" } } }, [TS]), "fam/🧬️schema/b/🛰️.proto": "//#region 🚪️Parsers\n", ...mod("off/x", { $id: id("off/x"), title: "X", type: "object", properties: { v: { type: "string" } } }, [TS]), [`off/${DIALECT_DIRECTORY}/${SCHEMA}`]: J({ dialect: "semio.schema-twins.dialect/v1", projection: "off" }), ...mod("none/y", { $id: id("none/y"), title: "Y", type: "object", properties: { v: { type: "string" } } }, [TS]), "fam/not-a-schema/🔣️.json": J({ title: "no meta" }), "fam/broken/🔣️.json": "{ nope", "fam/.hidden/🔣️.json": J({ ...meta, properties: {} }), "fam/node_modules/pkg/🔣️.json": J({ ...meta, properties: {} }) }, [["check", "--under", ".", "--strict"], ["generate", "--under", "."], ["check", "--under", ".", "--strict"]]);


const twoMessages = { ...dialectFile(), ...mod("fam/🧬️schema/a", { $id: id("fam/a"), title: "A", type: "object", required: ["v"], properties: { v: { type: "string" }, w: { type: "integer" }, list: { type: ["array", "null"], items: { type: "string" } } }, $defs: { B: { type: "object", properties: { x: { type: "string" } } } } }, [TS, PB, GQL, RS], true), ...mod("fam/🧬️schema/c", { $id: id("fam/c"), title: "C", type: "object", properties: { v: { type: "string" } } }, [TS, PB, GQL]), "fam/🧬️schema/a/🦀️.rs": `#[derive(Clone)]\n#[cfg_attr(test, derive(Debug))]\nstruct Unrelated {}\n` };
add("styles", twoMessages, [
  ["generate", "--under", "fam"],
  { derive: (read) => ({
    "fam/🧬️schema/a/🟦️.ts": read("fam/🧬️schema/a/🟦️.ts").split("\n").map((line) => line).reverse().join("\n") + "\n// comment\n\n\n",
    "fam/🧬️schema/a/🛰️.proto": "// leading comment\n\n" + read("fam/🧬️schema/a/🛰️.proto").split("\nmessage ").reverse().join("\nmessage "),
    "fam/🧬️schema/a/🔗️.graphql": "# note\n" + read("fam/🧬️schema/a/🔗️.graphql").replace(/\n/g, "\n\n"),
    "fam/🧬️schema/c/🔣️.json": JSON.stringify(JSON.parse(read("fam/🧬️schema/c/🔣️.json")), null, 4) + "\n",
  }) },
  ["check", "--under", "fam"], ["check", "--under", "fam", "--strict"], ["check", "--under", "fam", "--strict", "--explain", "--only", "typescript,protobuf,graphql"], ["generate", "--under", "fam", "--only", "json"], ["generate", "--under", "fam"], ["check", "--under", "fam", "--strict"],
]);
add("styles-ts-reorder", { ...dialectFile(), ...mod("fam/🧬️schema/a", { $id: id("fam/a"), title: "A", type: "object", properties: { v: { type: "string" }, o: { $ref: id("fam/b") } }, $defs: { Z: { type: "string" }, Y: { type: ["string", "null"] } } }), ...mod("fam/🧬️schema/b", { $id: id("fam/b"), title: "B", type: "object", properties: { v: { type: "string" } } }) }, [
  ["generate", "--under", "fam"],
  { derive: (read) => { const text = read("fam/🧬️schema/a/🟦️.ts"); return { "fam/🧬️schema/a/🟦️.ts": text.replace("type WireReader", "type WireReader, unusedName").replace(/\n\n/g, "\n  \n").replace(/: /g, ":  ") }; } },
  ["check", "--under", "fam", "--strict", "--explain"], ["check", "--under", "fam"],
]);
add("args-errors", { ...dialectFile(), ...mod("fam/🧬️schema/a", { $id: id("fam/a"), title: "A", type: "object", properties: { v: { type: "string" } } }) }, [
  ["bogus"], ["check", "--nope"], ["check", "--under"], ["check", "--under", "--strict"], ["check", "--only", "cobol"], ["check", "--only"], ["generate", "--out"], ["check", "--under", "fam", "extra", "--explain"], ["check", "--under", "fam", "--only", "json,typescript", "--strict"], ["--under", "fam"],
]);
add("out-dir", { ...dialectFile(), ...mod("fam/🧬️schema/a", { $id: id("fam/a"), title: "A", type: "object", properties: { v: { type: "string" } } }, [TS, PB]), ...mod("fam/🧬️schema/a/b", { $id: id("fam/ab"), title: "AB", type: "object", properties: { v: { type: "string" } } }, [TS]) }, [
  ["generate", "--under", "fam", "--out", "scratch/dir"], ["generate", "--under", "fam", "--out", "scratch/dir", "--only", "typescript"], ["check", "--under", "fam"], ["generate", "--under", "./fam/../fam/", "--only", "protobuf"], ["check", "--under", "fam", "--strict"],
]);
add("annotate", { ...dialectFile(),
  ...leaf("add", "AddThing", "AddThingPayload", { properties: { mutation: { const: "add" }, name: { type: "string" }, count: { type: "integer", minimum: 0, maximum: 200 }, odd: { type: "string" } } }),
  [`fam/🧬️mutations/add/${RS}`]: `${struct("AddThingPayload", ["pub name: String,", "pub count: u8,", "pub odd_value: crate::Odd,"])}\n`,
  ...mod("fam/🧬️schema/r", rec({ required: ["a"], properties: { a: { type: "string" }, bB: { type: "integer", minimum: 0 }, c: { type: "array", items: { type: "string" } }, d: { type: "string", enum: ["x"] } }, $defs: { Row: { type: "object", required: ["id"], properties: { id: { type: "string" }, n: { type: ["integer", "null"] } } }, Gone: { type: "object", properties: { q: { type: "string" } } }, Pre: { type: "object", "x-semio-rust": { derive: ["Clone"] }, properties: { z: { type: "string" } } } } }), [RS]),
  "fam/🧬️schema/r/🦀️.rs": `/// Docs of rec\n#[derive(Clone, Debug)]\n#[serde(deny_unknown_fields)]\n#[dsl(keyword = "rec", table)]\n${struct("RecRoot", ["/// the a", "#[state(persisted)]", "pub a: String,", "#[serde(skip)]", "pub b_b: Option<usize>,", "pub c: Option<Vec<String>>,", "pub d: Kind,"])}\n\n#[derive(Clone)]\n${struct("Row", ["pub id: String,", "pub n: Option<i64>,"])}\n\n#[derive(Clone)]\n${struct("Pre", ["pub z: String,"])}\n\n${struct("Gone", ["pub q: String,", "pub extra: bool,"])}\n`,
}, [["annotate", "--under", "fam"], ["annotate", "--under", "fam"], ["check", "--under", "fam", "--only", "rust,json", "--strict", "--explain"], ["generate", "--under", "fam", "--only", "rust"], ["check", "--under", "fam", "--strict"]]);

const snapshot = (root: string): Files => {
  const files: Files = {};
  const walk = (dir: string): void => { for (const entry of readdirSync(dir).sort()) { const path = join(dir, entry); if (statSync(path).isDirectory()) walk(path); else files[relative(root, path).split("\\").join("/")] = readFileSync(path, "utf8"); } };
  walk(root);
  return files;
};
const results: unknown[] = [];
for (const entry of cases) {
  const root = mkdtempSync(join(tmpdir(), "twins-oracle-"));
  const put = (files: Files): void => { for (const [path, text] of Object.entries(files)) { mkdirSync(dirname(join(root, path)), { recursive: true }); writeFileSync(join(root, path), text); } };
  put(entry.files);
  const fix = (text: string): string => text.split(root).join("<root>");
  const recorded: unknown[] = [];
  for (const step of entry.steps) {
    if (!Array.isArray(step)) { const write = "write" in step ? step.write : step.derive((path) => readFileSync(join(root, path), "utf8")); put(write); recorded.push({ write }); continue; }
    let exit = 0, stdout = "", error: string | undefined;
    try {
      const options = parseTwinArguments(root, step);
      if (options.command === "annotate") { const changed = annotateLeaves(options.scope); stdout = `[schema twins] annotate: ${changed.length} schema files now carry the Rust annotations of their committed structs.\n`; }
      else { const report = runTwins(root, step); stdout = renderTwinReport(options.command, report); if (report.problems.length > 0 || (options.command === "check" && (report.counts.drift > 0 || (options.strict && report.counts.style > 0)))) exit = 1; }
    } catch (failure) { exit = 1; error = fix((failure as Error).message); }
    recorded.push({ argv: step, exit, stdout: fix(stdout), ...(error === undefined ? {} : { error }) });
  }
  results.push({ name: entry.name, files: entry.files, steps: recorded, tree: snapshot(root) });
  rmSync(root, { recursive: true, force: true });
}
const attributeLines = ["#[derive(Clone, Debug)]", "#[serde(rename_all = \"camelCase\")]", "#[value(rename_all = \"camelCase\")]", "#[cfg_attr(test, derive(Debug))]", "#[canonical_json(owner = x)]", "#[dsl(keyword = \"a\")]", "#[state(persisted)]", "#[Serde(x)]", "#[serde(Skip)]", "#[a_b]", "#[a-b]", "#[ab]", "#[a b]", "#[a1]", "#[a_1]", "#[A]", "#[a]", "#[_x]", "#[$x]", "#[x.y]", "#[x,y]", "#[x;y]", "#[x:y]", "#[x/y]", "#[x@y]", "#[x*y]", "#[x&y]", "#[x#y]", "#[x%y]", "#[x`y]", "#[x^y]", "#[x+y]", "#[x<y]", "#[x=y]", "#[x>y]", "#[x|y]", "#[x~y]", "#[x!y]", "#[x?y]", "#[x(y]", "#[x[y]", "#[z]", "#[Z]", "#[0]", "#[9]", "é", "e", ""];
const collation: unknown[] = [];
for (const left of attributeLines) for (const right of attributeLines) collation.push({ left, right, order: Math.sign(left.localeCompare(right, "en")) });
const samples = ["{}", "[]", "1", "-0", "0.5", "1e21", "1e-7", "0.000001", "123456789012345678901234567890", "1.7976931348623157e308", "5e-324", "[1,2.50,1e2,-1E+2]", "{\"b\":1,\"a\":2,\"2\":3,\"1\":4,\"01\":5,\"4294967295\":6,\"4294967294\":7}", "{\"a\":1,\"a\":2,\"b\":3}", "\"\\u00e9\\ud83d\\ude00\\n\\t\\u0001\\u001f\\u007f/\"", "{\"x\":{\"y\":[{},[],{\"z\":null}]}}", "  [ true , false , null ]  ", "01", "1.", ".5", "+1", "[1,]", "{\"a\":}", "'a'", "nul", "\"\\x\"", "\"a\nb\"", "{\"__proto__\":1}", "\ufeff{}", "[1e400]", "9007199254740993", "100", "1.0", "0.1", "1e1", "12345678901234567890123", "-1.5e-10", "4.35", "0.30000000000000004"];
const jsonRoundTrips = samples.map((text) => { try { const value = JSON.parse(text); return { text, compact: JSON.stringify(value), indented: JSON.stringify(value, null, 2) }; } catch { return { text, compact: null, indented: null }; } });
const document = { cases: results, collation, jsonRoundTrips };
const schemaPath = `${base}/🧪️tests/🧫️fixtures/🧬️twin-vectors/🔣️.json`;
const { default: Ajv } = await import("/Users/ueli/Documents/semio/node_modules/ajv/dist/ajv.js");
const validate = new Ajv({ strict: false }).compile(JSON.parse(readFileSync(schemaPath, "utf8")));
if (!validate(document)) throw new Error(`vectors violate their schema: ${JSON.stringify(validate.errors)}`);
writeFileSync(out, `{"cases":[\n${results.map((entry) => JSON.stringify(entry)).join(",\n")}\n],\n"collation":[\n${collation.map((entry) => JSON.stringify(entry)).join(",\n")}\n],\n"jsonRoundTrips":[\n${jsonRoundTrips.map((entry) => JSON.stringify(entry)).join(",\n")}\n]}\n`);
console.log(`${results.length} cases`);
