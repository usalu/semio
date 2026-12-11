import { expect, test } from "bun:test";
import Ajv from "ajv";
import { Database } from "bun:sqlite";
import schema from "../🔣️.json" with { type: "json" };
import fixture from "./🔣️.json" with { type: "json" };
import { linkedHubModuleRouteV1, linkedHubModuleGuardV1 } from "../🟦️.ts";

test("linked Hub selection and route denial follow the neutral policy", () => {
  const validate = new Ajv().compile(schema), db = new Database(":memory:");
  for (const row of fixture.cases) {
    if (row.source !== null) expect(validate({ source: row.source })).toBe(row.source === "external-hub");
    const run = () => linkedHubModuleRouteV1(row.source ?? undefined, row.command as "build" | "serve", row.hub ?? undefined, row.localOnly ?? undefined, "sourcing");
    if (!row.accept) { expect(run).toThrow(); continue; }
    const route = run();
    expect(route !== undefined).toBe(row.selected);
    if (!route) continue;
    let handler!: (request: { url?: string }, response: { statusCode: number; setHeader(name: string, value: string): void; end(): void }, next: () => void) => void;
    linkedHubModuleGuardV1(route).configureServer({ middlewares: { use(value) { handler = value; } } });
    for (const suffix of ["", "/entry.js?x=1", "-other/entry.js", "/../other"]) {
      const raw = route + suffix; let ended = false, passed = false;
      const headers = new Map<string, string>();
      const response = { statusCode: 200, setHeader(name: string, value: string) { headers.set(name, value); }, end() { ended = true; } };
      handler({ url: raw }, response, () => { passed = true; });
      const expected = Boolean(db.query("select ? = '' or ? like '/entry.js%'").values(suffix, suffix)[0]?.[0]);
      expect(ended).toBe(expected); expect(passed).toBe(!expected); expect(headers.get("x-semio-dev-module-source")).toBe(expected ? "external-hub" : undefined);
    }
  }
  db.close();
});
