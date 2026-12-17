import { setTimeout as sleep } from "node:timers/promises";

/** 🧭️ Selects an explicitly verified, single-worker official host. */
export function officialHost(env) {
  const url = env.PDF_OFFICIAL_URL;
  const module = env.PDF_OFFICIAL_CUT_MODULE;
  const sourceRoot = env.PDF_OFFICIAL_SOURCE_ROOT;
  if (!url && !module && !sourceRoot) return undefined;
  if (!url || Boolean(module) !== Boolean(sourceRoot)) throw new Error("A PDF source cut requires the official origin, cut module, and source root");
  const parsed = new URL(url);
  if (parsed.protocol !== "http:" || parsed.hostname !== "127.0.0.1" || !parsed.port || parsed.pathname !== "/" || parsed.search || parsed.hash || parsed.username || parsed.password) throw new Error("Official PDF host must be an explicit loopback HTTP origin");
  const proof = env.PDF_ACCEPTANCE_STAGED_PROOF, instance = env.PDF_OFFICIAL_INSTANCE;
  if (!proof || !instance) throw new Error("Official PDF host requires a staged proof and official instance path");
  if (env.PDF_ACCEPTANCE_JOBS && env.PDF_ACCEPTANCE_JOBS !== "1") throw new Error("Official PDF host requires one worker");
  return { url: parsed.href, proof, instance, jobs: 1, ...(module && sourceRoot ? { cut: { module, sourceRoot } } : {}) };
}

/** 🩺 Waits for the official HTTP endpoint within a cancellable readiness window. */
export async function waitForOfficialHost(url, signal, timeoutMs = 30_000) {
  const deadline = performance.now() + timeoutMs;
  let latest = "no HTTP response";
  for (let remaining = deadline - performance.now(); remaining > 0; remaining = deadline - performance.now()) {
    signal.throwIfAborted();
    const attempt = AbortSignal.timeout(Math.ceil(Math.min(5000, remaining)));
    try {
      const response = await fetch(url, { signal: AbortSignal.any([signal, attempt]), redirect: "error" });
      await response.body?.cancel();
      signal.throwIfAborted();
      if (response.ok) return;
      latest = `HTTP ${response.status}`;
    } catch (error) {
      signal.throwIfAborted();
      latest = attempt.aborted ? "HTTP probe timed out" : String(error);
    }
    const delay = Math.min(500, deadline - performance.now());
    if (delay > 0) await sleep(delay, undefined, { signal }).catch(error => {
      signal.throwIfAborted();
      throw error;
    });
  }
  signal.throwIfAborted();
  throw new Error(`Official PDF host ${url} did not answer successfully within ${timeoutMs} ms (${latest})`);
}

/** 🧾️ Requires one successful browser delivery proof from each official locale. */
export function officialReceiptsComplete(verdicts) {
  const receipts = verdicts.filter(verdict => verdict.suite === "journey" && verdict.step === "the official browser received fresh PDF 1.7 editor WASM");
  return receipts.length === 2 && ["en-US", "de-DE"].every(locale => receipts.filter(receipt => receipt.evidence?.locale === locale && receipt.pass === true).length === 1);
}
