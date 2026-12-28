import { expect, test } from "bun:test";
import { isAbsolute, join, relative } from "node:path";
import Ajv from "ajv";
import { browserProductRootsV1 } from "../../../♻️activation/📂️paths/🟦️.ts";
import {repositoryCachePartitionRootDataV1} from "../../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts";
import { localSiteCatalogRootV1 } from "./🟦️.ts";
import cases from "./cases.json";

const workspace = process.cwd();
const sessions = browserProductRootsV1(workspace, "release").sessions;
const expected = join(sessions, "..", "static-sites", "trinity-rewriting", "session");
const catalogs: Record<string, string | undefined> = {
  exact: expected,
  relative: relative(workspace, expected),
  otherVariant: join(sessions, "..", "static-sites", "other", "session"),
  shared: join(sessions, "trinity-rewriting"),
  missing: undefined,
};
const validate = new Ajv().compile({
  type: "object",
  properties: { renderer: { const: "react" }, profile: { const: "release" }, variant: { const: "trinity-rewriting" }, catalog: { const: expected } },
  required: ["renderer", "profile", "variant", "catalog"],
  additionalProperties: false,
});

for (const row of cases) test(row.id, () => {
  const catalog = catalogs[row.catalog];
  const selection = () => localSiteCatalogRootV1(repositoryCachePartitionRootDataV1(workspace,"products"), row.variant, row.renderer, row.profile, catalog, row.hub ?? undefined);
  const localClaims = { renderer: row.renderer, profile: row.profile, variant: row.variant, catalog, ...(row.hub === null ? {} : { hub: row.hub }) };
  expect(validate(localClaims)).toBe(row.accepted);
  if (row.accepted) {
    expect(isAbsolute(selection())).toBe(true);
    expect(selection()).toBe(expected);
  } else {
    expect(selection).toThrow();
  }
});
