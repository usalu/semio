import { describe, expect, test } from "bun:test";
import Ajv from "ajv";
import { readFileSync } from "node:fs";
import { loadEnv } from "vite";
import fixture from "./🔣️browser-document-opt-in.json" with { type: "json" };
import schema from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/🧬️schema/🔣️.json" with { type: "json" };
import site from "../../../../../../../✏️s/🧑‍💻dev/🎭️variants/🧱️block/🌐️site/🔣️.json" with { type: "json" };
import * as projection from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🧩️engines/🟦️.ts";

describe("browser document site contract", () => {
  test("the production schema admits the Block opt-in and rejects nonbooleans", () => {
    const validate = new Ajv({ strict: false }).compile(schema);
    expect(validate({ ...site, browserDocuments: true })).toBe(true);
    expect(validate({ ...site, browserDocuments: "1" })).toBe(false);
  });

  test("Block declares its own browser-document choice", () => {
    expect((site as { browserDocuments?: boolean }).browserDocuments).toBe(true);
  });

  test("actual distribution projection enforces ownership for each case", () => {
    const project = (projection as unknown as { siteBrowserDocumentEnvironmentV1?: (site: unknown, environment: Readonly<Record<string, string>>) => Readonly<Record<string, string>> }).siteBrowserDocumentEnvironmentV1;
    expect(typeof project).toBe("function");
    for (const row of fixture.cases) {
      if ("reject" in row) expect(() => project!(row.site, row.environment)).toThrow();
      else expect(project!(row.site, row.environment).VITE_S_BROWSER_STORE).toBe(row.expected);
    }
  });

  test("the owned distribution passes the projection into Vite's environment", () => {
    const source = readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/📜️script.ts", "utf8");
    expect(source.includes("siteBrowserDocumentEnvironmentV1")).toBe(true);
    expect(/VITE_S_BROWSER_STORE\s*:\s*environment\.VITE_S_BROWSER_STORE/u.test(source)).toBe(true);
  });

  test("Vite accepts the explicit public environment value", () => {
    const previous = process.env.VITE_S_BROWSER_STORE;
    try {
      process.env.VITE_S_BROWSER_STORE = "1";
      expect(loadEnv("release", process.cwd()).VITE_S_BROWSER_STORE).toBe("1");
    } finally {
      if (previous === undefined) delete process.env.VITE_S_BROWSER_STORE;
      else process.env.VITE_S_BROWSER_STORE = previous;
    }
  });
});
