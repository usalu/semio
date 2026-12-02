/** 🧭️ Selects an explicitly verified, single-worker official host. */
export function officialHost(env) {
  const url = env.PDF_OFFICIAL_URL;
  if (!url) return undefined;
  const parsed = new URL(url);
  if (parsed.protocol !== "http:" || parsed.hostname !== "127.0.0.1" || !parsed.port || parsed.pathname !== "/" || parsed.search || parsed.hash || parsed.username || parsed.password) throw new Error("Official PDF host must be an explicit loopback HTTP origin");
  const proof = env.PDF_ACCEPTANCE_STAGED_PROOF, instance = env.PDF_OFFICIAL_INSTANCE;
  if (!proof || !instance) throw new Error("Official PDF host requires a staged proof and official instance path");
  if (env.PDF_ACCEPTANCE_JOBS && env.PDF_ACCEPTANCE_JOBS !== "1") throw new Error("Official PDF host requires one worker");
  return { url: parsed.href, proof, instance, jobs: 1 };
}

/** 🧾️ Requires one successful browser delivery proof from each official locale. */
export function officialReceiptsComplete(verdicts) {
  const receipts = verdicts.filter(verdict => verdict.suite === "journey" && verdict.step === "the official browser received fresh PDF 1.7 editor WASM");
  return receipts.length === 2 && ["en-US", "de-DE"].every(locale => receipts.filter(receipt => receipt.evidence?.locale === locale && receipt.pass === true).length === 1);
}
