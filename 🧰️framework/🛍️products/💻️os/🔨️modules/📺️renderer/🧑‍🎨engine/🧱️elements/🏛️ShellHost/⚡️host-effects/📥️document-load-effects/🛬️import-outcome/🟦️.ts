/** 🛬️ What an import did to the document, judged only after every operation it started has landed: an admitted operation
 * runs on, so the bytes read right after admission still show the old document. */
export async function importOutcomeV1(landings: readonly Promise<boolean>[], before: string | undefined, present: () => Promise<string | undefined>): Promise<"changed" | "unchanged" | "reported"> {
  const landed = await Promise.all(landings);
  if (before === undefined || before !== await present()) return "changed";
  return landed.every(Boolean) ? "unchanged" : "reported";
}
