import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { planCargoProfilePolicyV1, renderCargoProfileConfigurationV1, selectedCargoProfileCompositionsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🟦️.ts";
import fixture from "./architect-thin-selector.json";

test("the current authored policy selects the Architect release profile", () => {
  const owner = { owner: fixture.owner, kind: "repository" } as const;
  const args = ["build", "--package", fixture.package, "--", "-p", fixture.other];
  const compositions = selectedCargoProfileCompositionsV1(args);
  expect(compositions).toEqual([fixture.package]);
  const request = { version: 1, mode: "release", target: fixture.target, producer: "wasm-component", operation: "build", compositions } as const;
  const rendered = renderCargoProfileConfigurationV1(request, fixture.owner, "repository");
  expect(rendered.plan.target.lto).toBe(fixture.current);
  expect(Bun.TOML.parse(rendered.selectors.join("\n"))).toMatchObject({ profile: { release: { lto: fixture.current, "opt-level": "s", strip: "symbols" } } });
  expect(planCargoProfilePolicyV1({ ...request, compositions: [fixture.other] }, owner).target.lto).toBe(fixture.otherLto);
  const { compositions: _selected, ...unselected } = request;
  expect(planCargoProfilePolicyV1(unselected, owner).target.lto).toBe(fixture.selectionFree);
  const db = new Database(":memory:");
  try { expect((db.query("select ?1 - ?2 as required").get(fixture.observed, fixture.limit) as { required: number }).required).toBe(70363418); } finally { db.close(); }
});
