import Ajv from "ajv";
import fixture from "./window-shelf-scope.json" with { type: "json" };
for (const row of fixture.cases) {
  const shelf = new Map<string, string>();
  const key = (principal: unknown, document: string) => principal === null ? null : JSON.stringify([principal, document]);
  for (const entry of row.entries) shelf.set(key(entry.principal, entry.document)!, entry.value);
  const observed = row.queries.map(query => { const scoped = key(query.principal, query.document); return scoped === null ? null : shelf.get(scoped) ?? null; });
  if (!new Ajv().validate({ const: row.expected }, observed)) throw Error(row.name + ": " + JSON.stringify(observed));
  console.log(JSON.stringify({ case: row.name, observed }));
}
