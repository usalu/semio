/** 📐️ Independently checks the exported ASCII STL and its geometric extent. */
export function stlEvidence(bytes, bounds, tolerance) {
  const text = new TextDecoder("utf-8", { fatal: true }).decode(bytes);
  const lines = text.trim().split(/\r?\n/).map(line => line.trim());
  if (!/^solid(?:\s|$)/i.test(lines[0] ?? "") || !/^endsolid(?:\s|$)/i.test(lines.at(-1) ?? "")) throw Error("Missing ASCII STL envelope");
  const number = "[-+]?(?:\\d+\\.?\\d*|\\.\\d+)(?:[eE][-+]?\\d+)?";
  const vertex = new RegExp(`^vertex\\s+(${number})\\s+(${number})\\s+(${number})$`, "i");
  const points = lines.filter(line => /^vertex\s/i.test(line)).map(line => {
    const match = vertex.exec(line);
    if (!match) throw Error("Invalid STL vertex");
    return match.slice(1).map(Number);
  });
  const facets = lines.filter(line => /^facet normal\s/i.test(line)).length;
  if (!facets || facets * 3 !== points.length || facets !== lines.filter(line => /^endfacet$/i.test(line)).length) throw Error("Incomplete STL facets");
  for (let i = 0; i < points.length; i += 3) {
    const [a,b,c] = points.slice(i,i+3), u = b.map((v,j) => v-a[j]), v = c.map((v,j) => v-a[j]);
    if (!points.slice(i,i+3).flat().every(Number.isFinite) || Math.hypot(u[1]*v[2]-u[2]*v[1],u[2]*v[0]-u[0]*v[2],u[0]*v[1]-u[1]*v[0]) <= 1e-12) throw Error("Degenerate STL facet");
  }
  const actual = { min:[0,1,2].map(i => Math.min(...points.map(p => p[i]))), max:[0,1,2].map(i => Math.max(...points.map(p => p[i]))) };
  if (!bounds || !Number.isFinite(tolerance) || tolerance < 0 || ["min","max"].some(side => actual[side].some((v,i) => !Number.isFinite(bounds[side]?.[i]) || Math.abs(v-bounds[side][i]) > tolerance))) throw Error("STL bounds differ from source preview");
  return { bytes:bytes.length, facets, bounds:actual };
}

/** 🪪️ Accepts only complete evidence produced by this exact mounted run. */
export function wgpuTransferEvidence({expected, actual, result, modified, now}) {
  if (!expected || JSON.stringify(expected) !== JSON.stringify(actual) || !Number.isFinite(expected.started) || !Number.isFinite(modified) || modified < expected.started || modified > now || result?.url !== expected.url || result?.ok !== true || !Array.isArray(result.errors) || result.errors.length) return false;
  const d = result.detail;
  return d?.source?.ok === true && d.export?.bytes > 0 && d.export.facets > 0 && d.import?.picker === true && d.import?.geometry?.ok === true && d.import?.graph === true && d.import?.surfaceDrawn === true && d.import?.importedMeshDrawn === null && d.reload?.booted === true && d.reload?.graph === true && d.reload?.surfaceDrawn === true && d.reload?.importedMeshDrawn === null && d.reload?.geometry?.ok === true;
}
