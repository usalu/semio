/** 🛣️ Repairs publication startup only, before browser assertions begin. */
export async function runPublishedBrowserOrRepair(serve, repair) {
  const first = await serve();
  if (first.started || first.outcome.phase === "signal") return first.outcome;
  return (await repair(first.outcome)).outcome;
}
