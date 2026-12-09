import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "bun:test";
const here = dirname(fileURLToPath(import.meta.url));
const read = (...segments: string[]) => readFileSync(join(here, ...segments));
describe("high-strength-connection", () => {
  it("ships a headed DSL primary asset", () => {
    const text = read("../../../../🖼️assets/🔩️high-strength-connection/🔩️high-strength-connection/🗣️.dsl.semio").toString("utf8");
    expect(text.startsWith("semio norm.en1993.dsl v1\n")).toBe(true);
    expect(text.length).toBeGreaterThan(64);
  });
  it("ships an op log of codec-shaped mutation lines", () => {
    const lines = read("../../🖼️assets/🔧️high-strength-connection.op.semio").toString("utf8").split("\n").filter((line) => line.trim() !== "");
    expect(lines[0]).toBe("semio norm.en1993.op v1");
    const edits = lines.slice(1).filter((line) => !line.startsWith("#")).map((line) => JSON.parse(line) as Record<string, unknown>);
    expect(edits.length).toBeGreaterThanOrEqual(3);
    for (const edit of edits) expect(Object.keys(edit).length).toBeGreaterThanOrEqual(1);
  });
  it("ships the snapshot asset as the committed pack twin of the DSL", () => {
    const snapshot = read("../../🖼️assets/📡️high-strength-connection.spr.semio");
    expect(snapshot.length).toBeGreaterThan(64);
    expect(Buffer.compare(snapshot, read("../../../../🖼️assets/🔩️high-strength-connection/🎒️.pack.semio"))).toBe(0);
  });
});
