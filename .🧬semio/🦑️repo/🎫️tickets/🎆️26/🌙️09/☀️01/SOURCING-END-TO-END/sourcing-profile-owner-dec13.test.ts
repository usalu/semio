import { expect, test } from "bun:test";
import fixture from "./sourcing-profile-owner-dec13.json";
import { cargoProfileConstraintsForOwnerV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/📋️constraints/🟦️.ts";

test("Sourcing workspaces retain runtime constraints and unknown owners refuse", () => {
  const reference = cargoProfileConstraintsForOwnerV1("🌎️hub/Cargo.toml");
  expect(reference.length).toBeGreaterThan(0);
  for (const owner of fixture.owners) {
    const rows = cargoProfileConstraintsForOwnerV1(owner);
    expect(rows.map(({ package: name, optLevel, origin }) => [name, optLevel, origin])).toEqual(reference.map(({ package: name, optLevel, origin }) => [name, optLevel, origin]));
  }
  expect(() => cargoProfileConstraintsForOwnerV1("unknown/Cargo.toml")).toThrow();
});
