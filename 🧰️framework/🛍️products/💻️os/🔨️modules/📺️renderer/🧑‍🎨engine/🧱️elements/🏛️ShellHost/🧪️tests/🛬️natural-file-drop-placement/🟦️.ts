import { expect, test } from "bun:test";
import { JSDOM } from "jsdom";
import { planDroppedFilesV1 } from "../../🛬️natural-file-drop/🧩️placement/🟦️.ts";
import rows from "./🧫️fixtures/🔣️.json";

for (const row of rows) test(`dropped files: ${row.name}`, async () => {
  const sizes = new Map(row.files.map((file) => [file.name, { width: file.width ?? 0, height: file.height ?? 0 }]));
  const files = row.files.map((file) => new File([file.type === "image/svg+xml" ? `<svg xmlns="http://www.w3.org/2000/svg" id="${file.name}"/>` : new Uint8Array([1, 2, 3])], file.name, { type: file.type }));
  const steps = await planDroppedFilesV1(files, row.point === null ? undefined : { x: row.point[0]!, y: row.point[1]! }, async (file) => sizes.get(file.name)!);
  const described = steps.map((step) => step.kind === "import"
    ? { kind: step.kind, file: step.file.name, ...(step.args === undefined ? {} : { args: step.args }) }
    : { kind: step.kind, files: step.texts.map((text) => new (new JSDOM("").window.DOMParser)().parseFromString(text, "image/svg+xml").documentElement!), position: step.position, anchor: step.anchor });
  expect(described.map((step) => "files" in step ? { ...step, files: step.files!.map((root) => root.getAttribute("id") || root.getElementsByTagName("image")[0]!.getAttribute("id")) } : step)).toEqual(row.steps as never);
});
