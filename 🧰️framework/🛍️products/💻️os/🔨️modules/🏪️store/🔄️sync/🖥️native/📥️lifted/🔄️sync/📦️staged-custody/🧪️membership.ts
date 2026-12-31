import { test, expect } from "bun:test";
import Ajv from "ajv";

test("scoped staged membership follows the independent fixture", async () => {
  const cases = await Bun.file(new URL("./🧪️membership.json", import.meta.url)).json();
  const schema = await Bun.file(new URL("./🧬️membership.json", import.meta.url)).json();
  expect(new Ajv().validate(schema, cases)).toBe(true);
  for (const row of cases) expect(Object.keys(row.scope).every(key => row.scope[key] === row.claim[key]) && row.allowed && row.present).toBe(row.expect);
});

test("the actor adapter requires a minted group claim and a live port binding", async () => {
  const actor = await Bun.file(new URL("../../../📥️catalog-root.rs", import.meta.url)).text();
  const folder = await Bun.file(new URL("./🧩️membership.rs", import.meta.url)).text();
  expect(actor).toContain("claim: &'a AtomicGroupReference<'a>");
  expect(actor).toContain("document_binding(port.binding_generation, port.instance) != claim.binding()");
  expect(actor).toContain("actor_generation != port.actor_generation");
  expect(actor).toContain("effect.performed(quote.work)");
  expect(actor).toContain("catalog_claim_view!(ScopedCatalogClaim)");
  expect(folder).toContain("pub struct $name<'a>($crate::CatalogClaimView<'a>)");
  expect(actor).toContain("CatalogRosterStep<'a, ScopedCatalogClaim<'a>>");
  expect(folder).toContain("self.source.contains(&self.file.root)");
  expect(folder).toContain("it does not prove a secured tree or archive");
});
