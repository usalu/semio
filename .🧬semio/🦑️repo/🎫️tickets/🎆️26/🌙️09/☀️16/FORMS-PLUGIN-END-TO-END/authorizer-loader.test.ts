import {test, expect} from "bun:test";
import {transformSync} from "esbuild";
import {closureLiteralSitesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧭️sites/🟦️.ts";
import cases from "./authorizer-loader.json";

for (const row of cases) test(row.path, () => {
  expect(() => transformSync(row.source,{loader:row.loader as "js"|"jsx"|"ts"|"tsx",jsx:"preserve"})).not.toThrow();
  expect(closureLiteralSitesV1(row.path,row.source).map(site=>site.specifier).sort()).toEqual([...row.sites].sort());
});
