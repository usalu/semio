/** 🔎️ Ticket-only correlation of a fill handoff and its typed completion. */
export function traceCommitSource(code: string, id: string, includeActions = true): string {
  if (!id.includes("/💻️os/🔨️modules/")) return code;
  if (includeActions && id.includes("🚀️effect-dispatch/🟦️.ts")) {
    const marker = "    if (isCurrent()) await applyResponse(response, targetSession);";
    if (!code.includes(marker)) throw new Error("effect dispatch trace anchor missing");
    return code.replace(marker, `    if (action === "commit-fill") try {
      let cache; try { cache = JSON.parse(String(args?.solveJson ?? "")); } catch {}
      const rev = args?.sourceRevision;
      console.info("[wfc-commit-trace]", JSON.stringify({ phase: "admission", action, route: command === null ? "action" : "command", instance: baseSession.instanceId, revision: Array.isArray(rev) ? rev : null, cacheRevision: cache?.sourceRevision ?? null, assignments: cache?.commit?.assignments?.length ?? null, response: JSON.stringify(response).slice(0, 2048) }));
    } catch (error) { console.warn("[wfc-commit-trace-error]", String(error)); }
${marker}`);
  }
  if (id.includes("📐️Canvas2dHost/🟦️.tsx")) {
    const marker = "      data-surface-id={node.surfaceId}";
    if (!code.includes(marker)) throw new Error("canvas trace anchor missing");
    return code.replace(marker, marker + "\n      data-wfc-trace-layers={scene.layersJson}");
  }
  if (includeActions && id.includes("📡️operation-subscriptions/🟦️.ts")) {
    const marker = "        settleOperation(completion);";
    if (!code.includes(marker)) throw new Error("completion trace anchor missing");
    return code.replace(marker, `        try { console.info("[wfc-commit-trace]", JSON.stringify({ phase: "completion", instance: target.instanceId, completion: JSON.stringify(completion, (_, value) => typeof value === "bigint" ? String(value) : value).slice(0, 2048) })); } catch (error) { console.warn("[wfc-commit-trace-error]", String(error)); }
${marker}`);
  }
  return code;
}

/** 🧭️ Enables the quiet authored-canvas witness for strict Bitmap and Grid2D unless explicitly configured. */
export function canvasWitnessSetting(variant: string, smoke: boolean, configured: string | undefined): string | undefined {
  return configured ?? ((variant === "bitmap" || variant === "grid2d") && !smoke ? "1" : undefined);
}

/** 🎨️ Identifies the authored canvases with stable world-space layer records. */
export function authoredCanvasSurface(surface: string): boolean {
  return surface === "wfc.bitmap.input" || surface === "wfc.grid2d.surface.grid";
}

/** ♻️ Applies or removes the ticket witness setting without retaining an earlier default. */
export function setCanvasWitness(env: Record<string, string | undefined>, value: string | undefined): void {
  if (value === undefined) delete env.WFC_CANVAS_WITNESS;
  else env.WFC_CANVAS_WITNESS = value;
}
