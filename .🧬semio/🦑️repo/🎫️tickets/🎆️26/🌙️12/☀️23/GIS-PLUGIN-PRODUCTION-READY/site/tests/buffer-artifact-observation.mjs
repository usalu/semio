import { geoArea, geoCircle, geoDistance } from "d3-geo";
import polygonClipping from "polygon-clipping";

const canonical = (v) => Array.isArray(v) ? v.map(canonical) : v && typeof v === "object" ? Object.fromEntries(Object.keys(v).sort().map((k) => [k, canonical(v[k])])) : v;
export const features = (c) => {
  if (c?.type !== "FeatureCollection" || !Array.isArray(c.features)) throw new Error("Expected FeatureCollection");
  return c.features.map((f) => {
    if (f?.type !== "Feature" || !f.geometry) throw new Error("Expected feature with geometry");
    return JSON.stringify(canonical({ id: f.id, geometry: f.geometry, properties: f.properties ?? {} }));
  }).sort();
};
export const added = (before, after) => {
  const remaining = [...after];
  for (const f of before) {
    const index = remaining.indexOf(f);
    if (index < 0) throw new Error("A prior feature changed or disappeared");
    remaining.splice(index, 1);
  }
  return remaining;
};

export const selectedCount = (text, count) => new RegExp(`(?:^|\\D)${count} features selected\\b`).test(text);

const EARTH_RADIUS_METRES = 6371008.8;
const sampleSpan = 0.00000001;

function covers(rings, [x, y]) {
  const corner = (dx, dy) => [x + dx * sampleSpan, y + dy * sampleSpan];
  const sample = [corner(-1, -1), corner(1, -1), corner(1, 1), corner(-1, 1), corner(-1, -1)];
  return polygonClipping.intersection(rings, [sample]).length > 0;
}

function sphericalArea(polygon) {
  const area = geoArea(polygon);
  return Math.min(area, 4 * Math.PI - area);
}

/** 🧭 Check mixed coverage and measure each isolated point's exported buffer. */
export function checkBufferGeometry(geometries, fixture) {
  const parts = geometries.flatMap((geometry) =>
    geometry.type === "Polygon" ? [geometry.coordinates] : geometry.coordinates,
  );
  for (const { label, coordinate, covered } of fixture.probes) {
    if (parts.some((rings) => covers(rings, coordinate)) !== covered) {
      throw new Error(`Unexpected buffer coverage at ${label}`);
    }
  }

  const points = fixture.features.filter(({ geometry }) => geometry.type === "Point");
  let maxRadiusErrorMetres = 0;
  for (const { id, geometry: { coordinates: center } } of points) {
    const matches = parts.filter((rings) => covers(rings, center));
    if (matches.length !== 1 || matches[0].length !== 1) {
      throw new Error(`Expected one isolated point buffer for ${id}`);
    }
    const rings = matches[0];
    const radiusErrors = rings[0].map((vertex) =>
      Math.abs(geoDistance(center, vertex) * EARTH_RADIUS_METRES - fixture.metres),
    );
    const radiusError = Math.max(...radiusErrors);
    if (!Number.isFinite(radiusError) || radiusError > fixture.metres * 0.01) {
      throw new Error(`Incorrect radius for ${id}: maximum deviation ${radiusError} m`);
    }
    maxRadiusErrorMetres = Math.max(maxRadiusErrorMetres, radiusError);
    const degrees = fixture.metres / EARTH_RADIUS_METRES * 180 / Math.PI;
    const expected = sphericalArea(geoCircle().center(center).radius(degrees).precision(1)());
    const measured = sphericalArea({ type: "Polygon", coordinates: rings });
    if (Math.abs(measured - expected) / expected > 0.006) {
      throw new Error(`Incorrect buffer area for ${id}`);
    }
  }
  return { probes: fixture.probes.length, points: points.length, maxRadiusErrorMetres };
}
