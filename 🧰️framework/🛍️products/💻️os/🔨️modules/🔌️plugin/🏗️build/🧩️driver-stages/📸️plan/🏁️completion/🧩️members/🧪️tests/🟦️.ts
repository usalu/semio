import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./🔣️.json" with { type: "json" };
import { browserComponentFactoriesV1, browserComponentProvenanceV1, requireBrowserComponentGroupV1, type BrowserComponentGroupV1 } from "../🟦️.ts";

const source = fixture.publication as BrowserComponentGroupV1;
const { members, ...expected } = source;
const declarations = members.map(({ component, package: cargoPackage, cratePath }) => ({ component, package: cargoPackage, cratePath }));

test("browser group requires its exact ordered same-cut roster and receipts", () => {
  using db = new Database(":memory:");
  const oracle = db.query(`WITH supplied AS (
    SELECT key AS ordinal, json_extract(value, '$.component') AS component, json_extract(value, '$.package') AS package,
           json_extract(value, '$.cratePath') AS path, json_extract(value, '$.componentReceiptSha256') AS receipt FROM json_each(?1, '$.members')
  ), needed AS (
    SELECT key AS ordinal, json_extract(value, '$.component') AS component, json_extract(value, '$.package') AS package,
           json_extract(value, '$.cratePath') AS path FROM json_each(?2)
  )
  SELECT (SELECT count(*) FROM supplied)=(SELECT count(*) FROM needed)
    AND NOT EXISTS (SELECT ordinal, component, package, path FROM supplied EXCEPT SELECT * FROM needed)
    AND NOT EXISTS (SELECT 1 FROM supplied WHERE length(receipt) <> 64 OR receipt GLOB '*[^0-9a-f]*')
    AND json_extract(?1,'$.sourceCutDigest')=json_extract(?3,'$.sourceCutDigest')
    AND json_extract(?1,'$.browserReceiptSha256')=json_extract(?3,'$.browserReceiptSha256')
    AND json_extract(?1,'$.profile')=json_extract(?3,'$.profile') AS accepted`);
  for (const change of fixture.cases) {
    const input = structuredClone(fixture.publication);
    if ("remove" in change) input.members.splice(change.remove!, 1);
    if ("reverse" in change) input.members.reverse();
    if ("key" in change && change.key !== undefined) {
      const row = change.row === undefined ? input : input.members[change.row];
      Reflect.set(row!, change.key, change.value);
    }
    const result = oracle.get(JSON.stringify(input), JSON.stringify(declarations), JSON.stringify(expected)) as { accepted: number };
    expect(Boolean(result.accepted), change.name).toBe(change.accept);
    if (change.accept) expect(requireBrowserComponentGroupV1(input, expected, declarations)).toEqual(source);
    else expect(() => requireBrowserComponentGroupV1(input, expected, declarations)).toThrow();
  }
});

test("factory bases and provenance follow the actual complete members", () => {
  const group = requireBrowserComponentGroupV1(source, expected, declarations);
  expect(browserComponentFactoriesV1(group)).toEqual({ "format-editors": "format_editors_component", "format-viewers": "format_viewers_component" });
  expect(browserComponentProvenanceV1(group)).toMatch(/^[a-f0-9]{64}$/u);
  expect(browserComponentProvenanceV1({ ...group, members: [...group.members].reverse() })).not.toBe(browserComponentProvenanceV1(group));
});
