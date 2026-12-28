/** 🚪️ Law: what a person does reaches a program through the input funnel alone, where one opening state and one commit
 * order hold it. Every other place that calls into a program is named here with why it is not a person's input. */
import { expect, test } from "bun:test";
import { readdirSync, readFileSync } from "node:fs";
import { join, relative, sep } from "node:path";
import contract from "./🔣️.json" with { type: "json" };

const elements = join(import.meta.dirname, "../../../../..");

const sources = (folder: string): string[] => readdirSync(folder, { withFileTypes: true }).flatMap((entry) => {
  const path = join(folder, entry.name);
  if (entry.isDirectory()) return entry.name === "🧪️tests" ? [] : sources(path);
  return /(?<!\.test)\.tsx?$/.test(entry.name) ? [path] : [];
});

test("nothing but the named callers calls into a program", () => {
  const found: Record<string, Record<string, number>> = {};
  for (const file of contract.roots.flatMap((root) => sources(join(elements, root)))) {
    const text = readFileSync(file, "utf8");
    for (const method of contract.methods) {
      const count = text.match(new RegExp(`\\.${method}(?![A-Za-z0-9_])|(?<![A-Za-z0-9_.])${method}(?:\\?\\.)?\\(`, "g"))?.length ?? 0;
      if (count > 0) (found[relative(elements, file).split(sep).join("/")] ??= {})[method] = count;
    }
  }
  expect(found).toEqual(Object.fromEntries(Object.entries(contract.callers).map(([file, caller]) => [file, caller.calls])));
});

/** ✍️ Law: whatever writes the document out waits for the gestures still queued first, so that the last stroke is in the file. */
test("every way of writing the document waits behind the queued gestures", () => {
  const { file, wait, functions } = contract.writesAfterGestures;
  const source = readFileSync(join(elements, file), "utf8");
  for (const { name, before } of functions) {
    const start = source.indexOf(`const ${name} = async`);
    const body = source.slice(start, source.indexOf("\n  };", start));
    expect({ name, found: start >= 0, waits: body.includes(wait) && body.indexOf(wait) < body.indexOf(before) }).toEqual({ name, found: true, waits: true });
  }
});

/** 📣️ Law: an undo or redo is spoken only when the history can take that step. */
test("a history step is announced only when it can be taken", () => {
  const { file, announces, onlyWith } = contract.spokenHistory;
  const lines = readFileSync(join(elements, file), "utf8").split("\n").filter((line) => line.includes(announces));
  expect(lines.length).toBeGreaterThan(0);
  for (const line of lines) expect(line).toContain(onlyWith);
});
