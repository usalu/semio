/** 🔁️ A declared co-resident role pair switches in place through one bounded command; everything else keeps the (overlapped) succession. */
import { expect,it } from "vitest";
import { parseDialectCoordinate } from "@semio-tech/framework";
import fixture from "../../🧱️elements/🏛️ShellHost/🔀️surface-switch/🔁️role-residency/🧪️tests/🧫️fixtures/🔣️.json";
import { IN_PLACE_ROLE_SWITCH_COST_V1,SUCCESSION_ROLE_SWITCH_COST_V1,admitRoleResidencyV1,planRoleSwitchV1,type RoleResidencyV1 } from "../../🧱️elements/🏛️ShellHost/🔀️surface-switch/🔁️role-residency/🟦️.ts";

const apps = fixture.apps.map(app => ({ id: app.id,role: app.role as "editor" | "viewer",dialect: parseDialectCoordinate(app.coordinate) }));
const declarations = (coordinates: readonly string[]): RoleResidencyV1[] => coordinates.map(coordinate => admitRoleResidencyV1(fixture.owner,apps,{ schema: "semio.os.role-residency/v1",owner: fixture.owner,coordinate,roles: ["editor","viewer"] }));

for (const law of fixture.admission) it(`admits ${law.name}`,() => {
  if ("ok" in law) expect(admitRoleResidencyV1(fixture.owner,apps,law.payload).coordinate).toBe((law.payload as { coordinate: string }).coordinate);
  else expect(() => admitRoleResidencyV1(fixture.owner,apps,law.payload)).toThrow(law.code);
});

for (const law of fixture.plans) it(`plans ${law.name}`,() => {
  const plan = planRoleSwitchV1(apps,declarations(law.declared),law.capabilities,law.current,law.target);
  if ("code" in law) expect(plan).toEqual({ ok: false,code: law.code });
  else expect(plan).toEqual({ ok: true,path: law.path,cost: law.cost });
});

it("holds the in-place switch under its tight ceiling: one guest turn, no instance, no archive transfer",() => {
  const ceiling = fixture.ceiling.inPlace;
  expect(IN_PLACE_ROLE_SWITCH_COST_V1.guestTurnsMax).toBeLessThanOrEqual(ceiling.guestTurnsMax);
  expect(IN_PLACE_ROLE_SWITCH_COST_V1.instances).toBe(ceiling.instances);
  expect(IN_PLACE_ROLE_SWITCH_COST_V1.transfers).toBe(ceiling.transfers);
  expect(SUCCESSION_ROLE_SWITCH_COST_V1.guestTurnsMin).toBeGreaterThan(IN_PLACE_ROLE_SWITCH_COST_V1.guestTurnsMax!);
});
