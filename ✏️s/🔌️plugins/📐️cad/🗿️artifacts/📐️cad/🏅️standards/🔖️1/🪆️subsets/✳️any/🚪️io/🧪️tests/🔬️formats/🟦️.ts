import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { CAD_IO_EXPORT_FORMATS, CAD_IO_IMPORT_FORMATS, cadIoAcceptFilter, cadIoExportMenu } from "../../🟦️.ts";

const declared = JSON.parse(readFileSync(resolve(import.meta.dir, "../../../🧪️tests/🧫️fixtures/🚪️io/🧾️declared-formats/🔣️.json"), "utf8")) as { import: string[]; export: string[] };

test("the TypeScript io facet lists exactly the formats the language-agnostic fixture declares", () => {
  expect<string[]>([...CAD_IO_IMPORT_FORMATS]).toEqual(declared.import);
  expect<string[]>([...CAD_IO_EXPORT_FORMATS]).toEqual(declared.export);
});

test("ifc and png have no CAD route and are not offered", () => {
  for (const format of ["ifc", "png"]) {
    expect(cadIoAcceptFilter().split(",")).not.toContain(`.${format}`);
    expect(cadIoExportMenu().map((entry) => entry.format)).not.toContain(format as never);
  }
});

test("the accept filter and the export menu follow their own direction", () => {
  expect(cadIoAcceptFilter()).toBe(".dwg,.glb,.json,.obj,.step,.stl");
  expect(cadIoExportMenu().map((entry) => entry.label)).toEqual(["DWG", "GLTF", "JSON", "OBJ", "STEP", "STL"]);
});

test("the Rust declaration and the fixture agree", () => {
  const source = readFileSync(resolve(import.meta.dir, "../../../🧬️schema/📸️snapshot/🦀️.rs"), "utf8");
  const list = (name: string) => [...source.match(new RegExp(`${name}: &\\[&str\\] = &\\[([^\\]]*)\\]`))![1]!.matchAll(/"([a-z0-9]+)"/g)].map((match) => match[1]);
  expect(list("CAD_IMPORT_STDIO_KINDS")).toEqual(declared.import);
  expect(list("CAD_EXPORT_STDIO_KINDS")).toEqual(declared.export);
});

test("Open File's accepted extensions equal the declared import kinds, with a language-agnostic admission case per kind", () => {
  const admission = JSON.parse(readFileSync(resolve(import.meta.dir, "../../../🧪️tests/🧫️fixtures/📥️import-admission/🔣️.json"), "utf8")) as { kinds: Record<string, string[]>; admission: { name: string; outcome: string }[] };
  expect(Object.keys(admission.kinds)).toEqual(declared.import);
  expect(cadIoAcceptFilter().split(",").map((extension) => extension.slice(1))).toEqual(declared.import);
  for (const [kind, names] of Object.entries(admission.kinds)) {
    for (const name of names) expect(cadIoAcceptFilter().split(",")).toContain(`.${name.toLowerCase().split(".").pop() === "stp" ? "step" : name.toLowerCase().split(".").pop()}`);
    expect(names.length, kind).toBeGreaterThan(0);
  }
  expect(admission.admission.filter((entry) => ["step", "obj", "stl", "glb", "scene", "dwg"].includes(entry.outcome)).length).toBeGreaterThanOrEqual(6);
});
