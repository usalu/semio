/** 🧭️ Requires a current surface and observed mesh draws, or lines for an authorized wire fixture. */
export function liveMeshSurfaces(traces, windows, stats, {allowLines = false} = {}) {
  return Object.entries(traces).filter(([id, trace]) => {
    const meshDraws = trace.draws + (trace.translucent ?? 0) + (trace.materials ?? 0);
    const mesh = (stats[id]?.sceneInstances ?? 0) > 0 && trace.instances > 0 && meshDraws > 0;
    return windows.includes(id) && (stats[id]?.sceneDraws ?? 0) > 0 && (mesh || allowLines && trace.lines > 0) && trace.meshesHead && trace.meshesHead !== "[]";
  }).map(([surface, trace]) => ({ surface, instances: trace.instances, draws: trace.draws + (trace.translucent ?? 0) + (trace.materials ?? 0), lines: trace.lines ?? 0, meshesHead: trace.meshesHead.slice(0, 120) }));
}

/** 👁️ A viewer switch is complete only after publication and the viewer preview mounts. */
export function viewerPublished(lines, windows) {
  return windows.includes("procedural-view-preview") && lines.some(line => {
    const text = line.split("shell session switch ")[1];
    if (!text) return false;
    try { const row = JSON.parse(text); return row.step === "publish" && row.app === "s.procedural.generation3d@1/*#viewer"; } catch { return false; }
  });
}

/** ➕️ The add gesture must land, create a generation and reach stable geometry. */
export function addGenerationPassed(clicked, before, after, stable) {
  return Boolean(clicked?.delivered > 0 && clicked.hitUnderPointer?.id?.includes("add-generation") && Array.isArray(before) && Array.isArray(after) && after.some(path => !before.includes(path)) && stable);
}
/** 🌍️ Reads only scene observations emitted since the current row began. */
export function parseWorld3dTraces(lines, fromIndex = 0) {
  const byId = {};
  for (const line of lines.slice(fromIndex)) {
    const surface = /world3d surface=(\S+)/.exec(line)?.[1];
    if (!surface) continue;
    byId[surface] = {
      instances: Number(/ instances=(\d+)/.exec(line)?.[1] ?? 0),
      draws: Number(/ draws=(\d+)/.exec(line)?.[1] ?? 0),
      translucent: Number(/ translucent=(\d+)/.exec(line)?.[1] ?? 0),
      materials: Number(/ materials=(\d+)/.exec(line)?.[1] ?? 0),
      lines: Number(/ lines=(\d+)/.exec(line)?.[1] ?? 0),
      meshesHead: /meshesHead="((?:[^"\\]|\\.)*)"/.exec(line)?.[1] ?? null,
      camera: /camera="((?:[^"\\]|\\.)*)"/.exec(line)?.[1] ?? null,
      status: /status=Some\("((?:[^"\\]|\\.)*)"\)/.exec(line)?.[1] ?? null,
      count: (byId[surface]?.count ?? 0) + 1,
    };
  }
  return byId;
}

/** 🧭️ Anchors a fresh draw after the first imported graph while requiring the latest graph to match. */
export function importedGraphAnchor(lines, fromIndex) {
  const graph = line => line.includes("wgpu node-graph geometry surface=procedural-main");
  const imported = line => ["imported-source", "imported-geometry", "imported-preview"].every(id => line.includes(`"${id}"`));
  const latest = lines.findLastIndex((line, index) => index >= fromIndex && graph(line));
  if (latest < 0 || !imported(lines[latest])) return -1;
  const prior = lines.findLastIndex((line, index) => index >= fromIndex && index < latest && graph(line) && !imported(line));
  return lines.findIndex((line, index) => index >= fromIndex && index > prior && graph(line) && imported(line));
}

import { gradeMeshes } from "./🐍️example-oracle.mjs";

/** 📐️ Grades the current window's producer-published meshes against the authored example. */
export function publishedExampleEvidence(oracle, published, surfaceId) {
  const surfaces = (published?.surfaces ?? []).filter(surface => surface.surfaceId === surfaceId);
  if (surfaces.length !== 1) return { ok: false, reasons: ["expected preview surface is absent or ambiguous"] };
  const surface = surfaces[0], meshes = surface.meshes ?? [];
  const preview = meshes.find(mesh => mesh.id === oracle?.previewMeshId);
  return gradeMeshes(oracle, {
    meshCount: meshes.length, instanceCount: surface.instances?.length ?? 0, meshRoles: surface.roles ?? {}, meshIds: meshes.map(mesh => mesh.id),
    allBounds: surface.bboxMin && surface.bboxMax ? { min: surface.bboxMin, max: surface.bboxMax } : null,
    preview: preview ? { triangles: preview.indices / 3, edgeSegments: preview.edgePositions / 6, bounds: preview.bboxMin && preview.bboxMax ? { min: preview.bboxMin, max: preview.bboxMax } : null } : null,
  });
}

