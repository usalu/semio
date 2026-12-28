import { expect, test } from "bun:test";
import { confirmOpenedV1, reportCancelledOpenV1, reportFailedOpenV1, type RecoveryPorts } from "../🟦️.ts";
import fixture from "./🔣️.json" with { type: "json" };

test.each(fixture.cases)("$name", async ({ path, routes }) => {
  const asked: string[] = [];
  const ports: RecoveryPorts = {
    fetch: async (input, init) => {
      const url = new URL(input, "https://site.test");
      expect(url.searchParams.get("uri")).toBe(`folder://${path}`);
      asked.push(`${init?.method ?? "GET"} ${url.pathname.split("/").at(-1)}`);
      return Response.json([]);
    },
    storage: { getItem: () => null, setItem: () => {} },
    locale: "en",
  };
  expect(await confirmOpenedV1(ports, path, "d")).toBeNull();
  await reportCancelledOpenV1(ports, path, "d");
  await reportFailedOpenV1(ports, path, "d");
  expect(asked).toEqual(routes);
});
