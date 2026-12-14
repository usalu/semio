export function instrumentTerrainDispatch(source, kind) {
  if (kind === "outcome" || kind === "completion") {
    const pattern = kind === "outcome" ? /const ordinary\s*=\s*\[\]\s*;/u : /channel\.onOperationCompleted\(\(completion\)\s*=>\s*\{/u;
    let matched = false;
    const body = source.replace(pattern, original => {
      matched = true;
      return kind === "outcome" ? `try { for (const frame of frames) globalThis.__terrainTraceFrame?.("outcome", outcome.instanceId, frame); } catch {}\n${original}` : `${original} try { globalThis.__terrainTraceCompletion?.(completion); } catch {}`;
    });
    return { body, matched };
  }
  const pattern = kind === "chunks"
    ? /await\s+dispatchOne\s*\(\s*importAction\s*,\s*\{[\s\S]*?\}\s*\)\s*;/u
    : /frames\s*=\s*await\s+hopTrace\.timeAsync\(\s*["']channel["']\s*,\s*hopDetail\s*,\s*\(\s*\)\s*=>\s*client\.command\(\s*wire\.command\s*,\s*wire\.view\s*,\s*dispatch\s*\)\s*\)\s*;/u;
  const trace = kind === "chunks"
    ? phase => `if (importAction === "importElevationGridFile") { try { globalThis.__terrainTraceChunk?.("dispatch-${phase}", page.chunk, page.chunkCount, new TextEncoder().encode(page.payload).byteLength); } catch {} }`
    : phase => `if (actionId === "importElevationGridFile") { try { globalThis.__terrainTraceChunk?.("command-${phase}", null, null, ${phase === "start" ? "wire.command.byteLength" : "frames.length"}); } catch {} }`;
  let matched = false;
  const body = source.replace(pattern, original => { matched = true; return `${trace("start")}\n${original}\n${trace("end")}\n${kind === "command" ? `if (actionId === "importElevationGridFile") { try { globalThis.__terrainTraceCommand?.(frames, decodePackValue); } catch {} }` : ""}`; });
  return { body, matched };
}
