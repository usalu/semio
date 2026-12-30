import { browserMatrixProblems, proofOfConceptProblems, proofOfConceptUrl, releaseUrl } from "./📦️site-evidence.mjs";

export const documentMatches = (expected, actual) => typeof expected === "string" && typeof actual === "string" && expected === actual;

/** 🛑️ Chromium and Firefox report cancelled navigation requests with these exact codes. */
export const requestFailureIsFault = (failure) => !["net::ERR_ABORTED", "NS_BINDING_ABORTED"].includes(failure);

export function trackBrowserOrigin(context, url, fault) {
  const origin = new URL(url).origin;
  context.on("request", (request) => {
    const at = request.url();
    if (/^https?:/u.test(at) && new URL(at).origin !== origin) fault("external-request", at);
  });
}

export function trackMatrixPage(target, faults) {
  target.on("pageerror", (error) => faults.push(`pageerror: ${error.message}`));
  target.on("crash", () => faults.push(`crash: ${target.url()}`));
  target.on("console", (message) => { if (message.type() === "error") faults.push(`console: ${message.text().slice(0, 800)}`); });
  target.on("requestfailed", (request) => { const failure = request.failure()?.errorText ?? ""; if (requestFailureIsFault(failure)) faults.push(`requestfailed: ${request.url()} ${failure}`); });
  target.on("response", (response) => { if (response.status() >= 400) faults.push(`http: ${response.status()} ${response.url()}`); });
}

export function matrixStatusProblems(url, identity, rows) {
  if (!identity || !/^[a-f0-9]{64}$/u.test(identity.artifact ?? "")) return ["missing site identity"];
  if (url === releaseUrl && identity.profile === "release") return browserMatrixProblems(identity.artifact, rows);
  if (url === proofOfConceptUrl && identity.profile === "prototype") return proofOfConceptProblems(identity.artifact, rows);
  return ["site profile or URL does not match the requested matrix"];
}
