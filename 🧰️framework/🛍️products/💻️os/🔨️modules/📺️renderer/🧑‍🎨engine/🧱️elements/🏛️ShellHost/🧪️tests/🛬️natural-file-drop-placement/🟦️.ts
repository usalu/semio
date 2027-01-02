import { expect, test } from "bun:test";
import { JSDOM } from "jsdom";
import { planDroppedFilesV1 } from "../../🛬️natural-file-drop/🧩️placement/🟦️.ts";
import rows from "./🧫️fixtures/🔣️.json";
import budgets from "./🧫️fixtures/markup-budget.json";
import { commandWireMarkupBytesV1 } from "../../../🛠️ShellHelpers/🎞️media-import/command-wire.ts";

for (const row of rows) test(`dropped files: ${row.name}`, async () => {
  const sizes = new Map(row.files.map((file) => [file.name, { width: file.width ?? 0, height: file.height ?? 0 }]));
  const files = row.files.map((file) => new File([file.type === "image/svg+xml" || (file.type === "" && file.name.toLowerCase().endsWith(".svg")) ? `<svg xmlns="http://www.w3.org/2000/svg" id="${file.name}"/>` : new Uint8Array([1, 2, 3])], file.name, { type: file.type }));
  const measured: string[] = [];
  const steps = await planDroppedFilesV1(files, row.point === null ? undefined : { x: row.point[0]!, y: row.point[1]! }, async (file) => { measured.push(file.name); return sizes.get(file.name)!; });
  expect(measured).toHaveLength(row.measurements);
  const described = steps.map((step) => step.kind === "import"
    ? { kind: step.kind, file: step.file.name, ...(step.args === undefined ? {} : { args: step.args }) }
    : { kind: step.kind, files: step.texts.map((text) => new (new JSDOM("").window.DOMParser)().parseFromString(text, "image/svg+xml").documentElement!), position: step.position, anchor: step.anchor });
  expect(described.map((step) => "files" in step ? { ...step, files: step.files!.map((root) => root.getAttribute("id") || root.getElementsByTagName("image")[0]!.getAttribute("id")) } : step)).toEqual(row.steps as never);
});

for (const row of budgets) test(`dropped markup budget: ${row.name}`, async () => {
  const reads: string[] = [];
  const files = row.files.map(spec => {
    const file = new File([spec.text ?? Uint8Array.from(spec.bytes ?? [])], spec.name, {type: spec.mime});
    const text = file.text.bind(file), arrayBuffer = file.arrayBuffer.bind(file);
    file.text = () => { reads.push(spec.name); return text(); };
    file.arrayBuffer = () => { reads.push(spec.name); return arrayBuffer(); };
    return file;
  });
  const steps = await planDroppedFilesV1(files, undefined, async () => ({width: 4, height: 4}), true, row.textBound);
  expect(steps.map(step => step.kind)).toEqual(row.steps);
  expect(reads).toEqual(row.files.filter(spec => spec.materializes).map(spec => spec.name));
  for (const step of steps) if (step.kind === "import") expect(files).toContain(step.file);
  const inline = steps.flatMap(step => step.kind === "paste" ? step.texts : []);
  expect(inline.reduce((size, text) => size + Buffer.byteLength(text, "utf8"), 0)).toBeLessThanOrEqual(row.textBound);
});

test("a UTF-8 BOM can be stripped before the exact SVG text limit", async () => {
  const svg = "<svg/>";
  const file = new File([new Uint8Array([0xef, 0xbb, 0xbf]), svg], "bom.svg", { type: "image/svg+xml" });
  const steps = await planDroppedFilesV1([file], undefined, async () => ({ width: 0, height: 0 }), true, new TextEncoder().encode(svg).length);
  expect(steps).toEqual([{ kind: "paste", texts: [svg] }]);
});

test("the final decoded SVG text is checked against the limit", async () => {
  const file = new File([new Uint8Array([0xff, 0xff]), "<svg/>"], "invalid.svg", { type: "image/svg+xml" });
  const steps = await planDroppedFilesV1([file], undefined, async () => ({ width: 0, height: 0 }), true, 8);
  expect(steps).toEqual([{ kind: "import", file }]);
});

test("clipboard placement uses the selected plugin markup allowance", async () => {
  const file = new File(["<svg>" + " ".repeat(60_000) + "</svg>"], "large.svg", { type: "image/svg+xml" });
  const measure = async () => ({ width: 0, height: 0 });
  expect((await planDroppedFilesV1([file], undefined, measure, true, commandWireMarkupBytesV1("draw")))[0]?.kind).toBe("import");
  expect((await planDroppedFilesV1([file], undefined, measure, true, commandWireMarkupBytesV1("flow")))[0]?.kind).toBe("paste");
});
