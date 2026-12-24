import { expect, test } from "bun:test";
import { mkdtemp, readFile, readdir, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { HEARD_LINES, fileNameOf, keepEvidence, listenTo } from "./bim-evidence.ts";

function fakePage(screenshot: () => Promise<unknown> = async () => undefined) {
  const on: Record<string, (value: any) => void> = {};
  const listen = (name: string, run: (value: any) => void) => { on[name] = run; };
  return { page: { on: listen, context: () => ({ on: listen }), screenshot, evaluate: async () => ({ url: "x" }) }, on };
}
const put = (id: string, bytes: number[], method = "PUT") => ({ method: () => method, url: () => `http://127.0.0.1:1/semio-backbone?uri=folder&documentId=${id}`, postDataBuffer: () => Buffer.from(bytes) });

test("a failed step keeps the console, the page and the last written model", async () => {
  const out = await mkdtemp(join(tmpdir(), "evidence-"));
  try {
    const { page, on } = fakePage();
    const heard = listenTo(page);
    on.console!({ type: () => "error", text: () => "boom" });
    on.request!(put("doc/1", [1, 2]));
    on.request!(put("doc/1", [1, 2, 3]));
    on.request!(put("doc/1", [9], "GET"));
    const folder = await keepEvidence(page, heard, out, "walls: outer", ["one wall is missing"]);
    expect((await readdir(folder)).sort()).toEqual(["console.txt", "model-doc_1.semio", "page.json", "report.json"]);
    expect([...await readFile(join(folder, "model-doc_1.semio"))]).toEqual([1, 2, 3]);
    expect(await readFile(join(folder, "console.txt"), "utf8")).toContain("error boom");
    expect(JSON.parse(await readFile(join(folder, "report.json"), "utf8"))).toMatchObject({ step: "walls: outer", findings: ["one wall is missing"], missing: [] });
  } finally { await rm(out, { recursive: true }); }
});

test("a part that cannot be taken is named and does not end the run", async () => {
  const out = await mkdtemp(join(tmpdir(), "evidence-"));
  try {
    const { page } = fakePage(async () => { throw new Error("page is gone"); });
    const folder = await keepEvidence(page, listenTo(page), out, "roof", []);
    expect(JSON.parse(await readFile(join(folder, "report.json"), "utf8")).missing).toEqual(["screen: page is gone", "model: the editor has not written any document yet"]);
  } finally { await rm(out, { recursive: true }); }
});

test("the console keeps its newest lines and names stay inside the folder", () => {
  const { page, on } = fakePage();
  const heard = listenTo(page);
  for (let index = 0; index < HEARD_LINES + 5; index += 1) on.console!({ type: () => "log", text: () => `line ${index}` });
  expect(heard.lines.length).toBe(HEARD_LINES);
  expect(heard.lines.at(-1)).toEndWith(`line ${HEARD_LINES + 4}`);
  expect(fileNameOf("../../a b")).toBe(".._.._a_b");
});
