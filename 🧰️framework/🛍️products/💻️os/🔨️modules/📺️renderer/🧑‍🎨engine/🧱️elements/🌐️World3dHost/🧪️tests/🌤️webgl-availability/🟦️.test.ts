/** 🧪️ Checks the browser-shaped availability probe against an independent SQLite decision. */
import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import { worldWebglAvailable } from "../../🌤️view-environment/🟦️.ts";
import cases from "../../🧫️fixtures/🌤️webgl-availability/🔣️.json";
import schema from "../../🧫️fixtures/🌤️webgl-availability/🧬️schema/🔣️.json";

test("a browser without the WebGL2 interface reports an unavailable 3D view", () => {
  const documentBefore = Object.getOwnPropertyDescriptor(globalThis, "document");
  const webglBefore = Object.getOwnPropertyDescriptor(globalThis, "WebGL2RenderingContext");
  const db = new Database(":memory:");
  try {
    expect(new Ajv({ strict: true }).validate(schema, cases)).toBe(true);
    delete (globalThis as any).WebGL2RenderingContext;
    for (const row of cases) {
      let probes = 0, released = 0;
      if (row.document) Object.defineProperty(globalThis, "document", { configurable: true, value: { createElement: () => ({ getContext: () => { probes++; if (row.context === "throws") throw Error("denied"); return row.context === "available" ? { getExtension: () => ({ loseContext: () => { released++; } }) } : null; } }) } });
      else delete (globalThis as any).document;
      const expected = db.query<{ value: number }, [number, string]>("select case when ?1=0 or ?2='available' then 1 else 0 end value").get(Number(row.document), row.context)!;
      expect(Boolean(expected.value), row.id).toBe(row.available);
      expect(worldWebglAvailable(), row.id).toBe(row.available);
      expect([probes, released], row.id).toEqual([row.probes, row.released]);
    }
  } finally {
    if (documentBefore) Object.defineProperty(globalThis, "document", documentBefore); else delete (globalThis as any).document;
    if (webglBefore) Object.defineProperty(globalThis, "WebGL2RenderingContext", webglBefore); else delete (globalThis as any).WebGL2RenderingContext;
    db.close();
  }
});
