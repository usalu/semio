export function instrumentSurfaceProbeV1(source) {
  const replace = (needle, value) => {
    if (source.split(needle).length !== 2) throw new Error(`Surface probe site mismatch: ${needle}`);
    source = source.replace(needle, value);
  };
  const emit = `const bimSurfaceProbe = value => { const rows = globalThis.__bimSurfaceProbe ??= []; rows.push(value); if (rows.length > 512) rows.shift(); };\n`;
  replace('  const windows = windowHostContextBindings(instanceId, request.windows ?? [], view).flatMap((binding) => {', '  bimSurfaceProbe({kind:"requested-windows", instanceId, windows:(request.windows ?? []).map(({key,bodyKey}) => ({key,bodyKey}))});\n  const windows = windowHostContextBindings(instanceId, request.windows ?? [], view).flatMap((binding) => {');
  replace('    if (!viewState) return [];\n    const bodyKey = binding.bodyKey;', '    bimSurfaceProbe({kind:"window", surface:binding.surface, bodyKey:binding.bodyKey, windowKey:binding.windowKey, hasContext:!!viewState});\n    if (!viewState) return [];\n    const bodyKey = binding.bodyKey;');
  replace('    if (!surfaceId) {\n      continue;\n    }', '    if (!surfaceId) { bimSurfaceProbe({kind:"patch", actorId, verdict:"missing-surface"});\n      continue;\n    }');
  replace('    if (desynced) {\n      continue;\n    }', '    if (desynced) { bimSurfaceProbe({kind:"patch", actorId, surface:surfaceId, verdict:"desynced", revision:patch.revision, baseRevision:patch.baseRevision});\n      continue;\n    }');
  replace('      accepted.push(patch);', '      accepted.push(patch);\n      bimSurfaceProbe({kind:"patch", actorId, surface:surfaceId, verdict:"accepted", revision:patch.revision, baseRevision:patch.baseRevision});');
  return emit + source;
}

export function instrumentSurfaceContinuationV1(source) {
  const needle = '              if (stop === "sliced" && owed && pending.size > 0';
  if (source.split(needle).length !== 2) throw new Error("Surface continuation probe site mismatch");
  return source.replace(needle, '              { const rows = globalThis.__bimSurfaceProbe ??= []; rows.push({kind:"refresh", instanceId, stop, owed, unfinished, pending:[...pending], missing:[...missingAtSubmission()], continuations, patches, handoffs, effects:effects.length}); if (rows.length > 512) rows.shift(); }\n' + needle);
}
