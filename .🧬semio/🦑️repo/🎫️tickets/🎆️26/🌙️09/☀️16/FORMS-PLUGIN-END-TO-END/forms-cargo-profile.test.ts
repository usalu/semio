import { test, expect } from "bun:test";
import Ajv from "ajv";
import fixture from "./forms-cargo-profile.json";
import policy from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/📋️constraints/🔣️.json";
import schema from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/📋️constraints/🧬️schema/🔣️.json";
import { cargoProfileConstraintsForOwnerV1, renderCargoProfileConfigurationV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🟦️.ts";

test("Forms workspace uses the Hub runtime Cargo profile policy", () => {
  expect(new Ajv({ strict: false }).validate(schema, policy)).toBe(true);
  expect((policy.owners as Record<string, string>)[fixture.owner]).toBe(fixture.group);
  const rows = cargoProfileConstraintsForOwnerV1(fixture.owner);
  expect(rows.every(row => row.owner === fixture.owner)).toBe(true);
  const normalize = (owner: string) => cargoProfileConstraintsForOwnerV1(owner).map(({ owner: _, ...row }) => row);
  const rendered = renderCargoProfileConfigurationV1(fixture.request, fixture.owner, "repository");
  expect(rendered.plan.workspaceOwner).toBe(fixture.owner);
  expect(rendered.plan.role).toBe("component");
  for (const peer of fixture.peers) {
    expect(normalize(fixture.owner)).toEqual(normalize(peer));
    expect(rendered.selectors).toEqual(renderCargoProfileConfigurationV1(fixture.request, peer, "repository").selectors);
  }
});
