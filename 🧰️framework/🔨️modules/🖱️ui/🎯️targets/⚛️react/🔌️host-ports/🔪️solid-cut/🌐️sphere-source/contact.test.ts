import { expect, test } from "bun:test";
import Decimal from "decimal.js";
import { exactSphereContact, planeMissesSphereInterior } from "./contact.ts";
import fixture from "./contact-cases.json";
import type { SphereCutVector } from "../🌐️sphere-cut/🟦️.ts";

const point = (coordinates: number[]): SphereCutVector => [coordinates[0]!, coordinates[1]!, coordinates[2]!];

const Wide = Decimal.clone({ precision: 100 });
for (const row of fixture.sphereContacts) test(row.name, () => {
  const [a, b] = row.radii as [number, number];
  const distance = row.a.reduce((sum, value, axis) => sum.plus(new Wide(value).minus(row.b[axis]!).pow(2)), new Wide(0));
  const sum = new Wide(a).plus(b), difference = new Wide(b).minus(a);
  const oracle = distance.gte(sum.pow(2)) ? "separated" : difference.gte(0) && distance.lte(difference.pow(2)) ? "covered" : null;
  expect(oracle).toBe(row.contact);
  expect(exactSphereContact({ center: point(row.a), radius: a }, { center: point(row.b), radius: b }) ?? null).toBe(oracle);
});

for (const row of fixture.planeContacts) test(row.name, () => {
  const offset = row.origin.reduce((sum, value, axis) => sum.plus(new Wide(value).minus(row.center[axis]!).times(row.normal[axis]!)), new Wide(0));
  const normSquared = row.normal.reduce((sum, value) => sum.plus(new Wide(value).pow(2)), new Wide(0));
  const oracle = !normSquared.isZero() && offset.pow(2).gte(normSquared.times(new Wide(row.radius).pow(2)));
  expect(oracle).toBe(row.disjoint);
  expect(planeMissesSphereInterior({ center: point(row.center), radius: row.radius }, point(row.origin), point(row.normal))).toBe(oracle);
});
