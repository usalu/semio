import { describe, expect, it } from "vitest";
import Ajv from "ajv";
import fixture from "./🧫️route.json";
import { localHubKindKeyV1, localIoMatrixRouteV1 } from "./🧭️route.ts";

describe("I/O matrix route contract", () => {
  it("matches the language-neutral cases and Ajv's independent route schema", () => {
    const validate = new Ajv().compile({ type: "array", items: { type: "string" }, anyOf: [{ contains: { const: "--local-hub" }, not: { anyOf: [{ contains: { const: "--serve" } }, { contains: { const: "--hub" } }] } }, { contains: { const: "--serve" }, not: { contains: { const: "--local-hub" } } }] });
    expect(fixture.schema).toBe("semio.hub.io-matrix-route/v1");
    for (const row of fixture.cases) {
      expect(validate(row.args)).toBe(row.result !== "invalid");
      if (row.result === "invalid") expect(() => localIoMatrixRouteV1(row.args)).toThrow();
      else expect(localIoMatrixRouteV1(row.args)).toBe(row.result === "local-hub");
    }
  });
  it("resolves the offered XLSX dialect to its hosted editor", () => {
    const row = fixture.hostedXlsx;
    const app = row.programs[0]!;
    const dialect = row.choice.dialect;
    expect(new Ajv().validate({ type: "string", const: `${dialect.artifactKind}@${dialect.standard}/${dialect.subset}#editor` }, app.appId)).toBe(true);
    expect(localHubKindKeyV1(JSON.stringify(row.choice), row.programs)).toBe(row.key);
    expect(localHubKindKeyV1(JSON.stringify(row.choice), [])).toBeNull();
    expect(localHubKindKeyV1(JSON.stringify(row.choice), [...row.programs, ...row.programs])).toBeNull();
  });
});
