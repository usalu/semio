const LABELS = Object.freeze({ en: { raster: "Rendering page", recognize: "Recognizing text", review: "Review recognized text", cancelled: "Cancelled", applied: "Text applied" }, de: { raster: "Seite wird gerendert", recognize: "Text wird erkannt", review: "Erkannten Text prüfen", cancelled: "Abgebrochen", applied: "Text übernommen" } });
/** 🧪️ Ticket-only lifecycle model; it does not allocate or render a PDF page. */
export function draft(request) {
  const { id, revision, language, ui, work } = request;
  if (!id || !revision || !["en", "de"].includes(language) || !LABELS[ui] || !Number.isSafeInteger(work) || work < 1 || work > 1000000) throw Error("invalid request");
  let phase = "raster", completed = 0, words = [], history = 0, transaction;
  return {
    step(grant) {
      if (phase !== "raster" || !Number.isSafeInteger(grant) || grant < 0) return 0;
      const paid = Math.min(grant, 4096, work - completed);
      completed += paid;
      if (completed === work) phase = "recognize";
      return paid;
    },
    recognized(result) {
      if (phase !== "recognize" || result.id !== id || result.revision !== revision || !Array.isArray(result.words) || result.words.some(word => typeof word !== "string" || !word)) return false;
      words = [...result.words]; phase = "review"; return true;
    },
    cancel() { if (!["raster", "recognize", "review"].includes(phase)) return false; phase = "cancelled"; return true; },
    apply(currentRevision) {
      if (phase !== "review" || revision !== currentRevision || words.length === 0) return false;
      transaction = { mutations: ["SetFont", "SetPageContent"], operators: ["q", "BT", "Tf", "3 Tr", ...words.flatMap(() => ["Tm", "Tj"]), "ET", "Q"] };
      history = 1; phase = "applied"; return true;
    },
    view() { return { phase, completed, status: LABELS[ui][phase], history, ...transaction }; },
  };
}
