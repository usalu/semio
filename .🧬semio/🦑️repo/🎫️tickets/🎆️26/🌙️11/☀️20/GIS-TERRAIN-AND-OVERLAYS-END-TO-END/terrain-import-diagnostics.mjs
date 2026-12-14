export const safeTerrainDiagnosticText = value => {
  const text = String(value ?? "");
  return /(?:payload|ncols|nrows|base64|data:)/iu.test(text) ? "[redacted]" : text.replace(/\s+/gu, " ").slice(0, 256);
};

export async function waitTerrainImport(wait, { page, shell, errors, pickerTrace = false, report = value => console.error("[DEBUG] Terrain maximum import", JSON.stringify(value)) }) {
  try { return await wait(); }
  catch (error) {
    let timer;
    try {
      const capture = async () => {
        const [raw, notices, picker] = await Promise.all([shell.getAttribute("data-history-json", { timeout: 2000 }).catch(() => null), page.locator('[role="alert"], [role="status"]').allTextContents().catch(() => []), pickerTrace ? page.evaluate(() => ({ ...globalThis.__terrainPickerTrace, dispatch: globalThis.__terrainDispatchTrace ?? null, completion: globalThis.__terrainCompletionTrace ?? null })).catch(() => null) : null]);
        let history = null;
        try { const state = JSON.parse(raw); history = { cursor: state.cursor, entries: state.entries, canUndo: state.canUndo, actionIds: Array.isArray(state.actionIds) ? state.actionIds.slice(-12).map(safeTerrainDiagnosticText) : [] }; } catch {}
        return { history, notices: notices.slice(-8).map(safeTerrainDiagnosticText), errors: errors.slice(-8).map(safeTerrainDiagnosticText), ...(pickerTrace ? { picker } : {}) };
      };
      const bounded = await Promise.race([capture(), new Promise(resolve => { timer = setTimeout(() => resolve({ diagnostic: "timeout" }), 3000); })]);
      report(bounded);
    } catch {} finally { clearTimeout(timer); }
    throw error;
  }
}
