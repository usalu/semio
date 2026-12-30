import { expect, test } from "vitest";
import { createWgpuPageHostIo } from "./🟦️.ts";

test("the worker reads the page catalog after a confirmed admission", async () => {
  let documents: unknown[] = [];
  const catalog = { catalog: () => ({ documents }), admit: async (document: unknown) => { documents = [document]; return true; }, retire: async () => false, dispose: () => {} };
  const io = createWgpuPageHostIo({} as never, undefined, catalog as never);
  const document = { documentId: "weather" };
  expect(await io(JSON.stringify({ op: "local-catalog-admit", document }), null)).toBe("true");
  expect(JSON.parse(await io(JSON.stringify({ op: "local-catalog-read" }), null))).toEqual({ documents: [document] });
});
