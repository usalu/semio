import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { Box3, EllipseCurve, ShapeUtils, Vector2, Vector3 } from "three";

const fixture = JSON.parse(await readFile("✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🧫️cases/press-brake.json", "utf8"));
const sheet = new Box3(new Vector3(...fixture.sheet.min), new Vector3(...fixture.sheet.max));
const extent = sheet.getSize(new Vector3());
const check = (actual, expected, tolerance = 1e-12) => assert(Math.abs(actual - expected) < tolerance, `${actual} differs from ${expected}`);
const thickness = extent.z;
for (const row of fixture.cases) {
  const { insideRadius, angle, span, ratedThickness, dieOpening, maxStroke, tableLength } = { ...fixture.tool, ...row };
  const [x, line, z] = row.position ?? fixture.tool.pose.position;
  const neutral = insideRadius + thickness / 2;
  const inside = neutral * angle / 2;
  const lead = line - sheet.min.y - inside;
  const trailing = sheet.max.y - line - inside;
  const half = angle / 2;
  const shoulderLeg = (dieOpening / 2 - neutral * Math.sin(half)) / Math.cos(half);
  const stroke = dieOpening / 2 * Math.tan(half) - neutral * (1 / Math.cos(half) - 1);
  const material = Object.hasOwn(row, "material") ? row.material : fixture.sheet.material;
  const accepted = material === "mildSteel" && (row.stockAngle ?? 0) === 0 && z === sheet.max.z
    && insideRadius > 0 && angle > 0 && angle < Math.PI && thickness <= ratedThickness
    && x - Math.min(span, tableLength) / 2 <= sheet.min.x && x + Math.min(span, tableLength) / 2 >= sheet.max.x && lead > 0 && trailing > 0
    && shoulderLeg >= 0 && lead >= shoulderLeg && trailing >= shoulderLeg && stroke > 0 && stroke <= maxStroke;
  assert.equal(accepted, row.admitted, row.id);
  if (!accepted) continue;

  const tangent = sheet.min.y + lead;
  const centerZ = sheet.min.z + insideRadius + thickness;
  const arc = radius => new EllipseCurve(tangent, centerZ, radius, radius, -Math.PI / 2, angle - Math.PI / 2, false, 0).getPoints(4096);
  const outer = arc(insideRadius + thickness);
  const inner = arc(insideRadius);
  const direction = new Vector2(Math.cos(angle), Math.sin(angle));
  const outerTip = outer.at(-1).clone().addScaledVector(direction, trailing);
  const innerTip = inner.at(-1).clone().addScaledVector(direction, trailing);
  const outline = [new Vector2(sheet.min.y, sheet.min.z), ...outer, outerTip, innerTip,
    ...inner.toReversed(), new Vector2(sheet.min.y, sheet.max.z)];
  check(Math.abs(ShapeUtils.area(outline)) * extent.x, fixture.expected.volume, 1e-10);
  check(outerTip.distanceTo(innerTip), fixture.expected.thickness);
  if (row.id === "quarter-turn") {
    check(neutral, fixture.expected.neutralRadius);
    check(stroke, fixture.expected.stroke);
    check(2 * inside, fixture.expected.developedArcLength);
    check(lead, fixture.expected.firstFlangeLength);
    check(trailing, fixture.expected.secondFlangeLength);
    outer[0].clone().lerp(inner[0], 0.5).toArray().forEach((value, i) => check(value, fixture.expected.firstNeutralEnd[i]));
    outerTip.clone().lerp(innerTip, 0.5).toArray().forEach((value, i) => check(value, fixture.expected.movingNeutralTip[i]));
  }
}
console.log("Three.js agrees with exact bend radius, flange location, constant thickness and conserved material volume");
