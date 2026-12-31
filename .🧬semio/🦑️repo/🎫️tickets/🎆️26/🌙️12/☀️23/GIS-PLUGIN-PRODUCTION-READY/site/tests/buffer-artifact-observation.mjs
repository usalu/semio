const canonical = (v) => Array.isArray(v) ? v.map(canonical) : v && typeof v === "object" ? Object.fromEntries(Object.keys(v).sort().map((k) => [k, canonical(v[k])])) : v;
export const features = (c) => {
  if (c?.type !== "FeatureCollection" || !Array.isArray(c.features)) throw new Error("Expected FeatureCollection");
  return c.features.map((f) => {
    if (f?.type !== "Feature" || !f.geometry) throw new Error("Expected feature with geometry");
    return JSON.stringify(canonical({ geometry: f.geometry, properties: f.properties ?? {} }));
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
