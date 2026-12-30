/** 🩺️ Faults an actual authored local-site core request, then uses its real boot recovery. */
import texts from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🚀️boot/🔣️.json" with { type: "json" };

const core = "/🔌️plugin-modules/📸️remodel/semio_hub_remodel_component.core.wasm.gz.bin";
const partPattern = /^\/semio-parts\/[0-9a-f]{64}\.gzpart$/u;

/** 🧾️ Requires the observed fault and a recovered shell at the audited network path. */
export function completeLocalRecoveryV1(proof, core, mode, locale) {
  const kind = core.format === "split-gzip" ? "split" : "direct";
  const failure = texts[locale === "de-DE" ? "de" : "en"].failed;
  return proof?.target?.kind === kind && proof.target.path === core.recoveryPath &&
    (kind === "split" ? partPattern.test(proof.target.path) : proof.target.path === "/" + core.path) &&
    proof.mode === mode && proof.locale === locale && Number.isSafeInteger(proof.hits) && proof.hits > 0 &&
    typeof proof.message === "string" && proof.message.includes(failure) && proof.recovered === true;
}

/** 🎯️ Identifies the primary core's real network request from the local packing manifest. */
export function selectLocalRecoveryTargetV1(manifest) {
  if (!manifest || manifest.version !== 1 || !Array.isArray(manifest.files) || !Array.isArray(manifest.entries) || !manifest.entries.length) throw Error("A local site manifest with module entries is required");
  const found = manifest.files.filter(row => typeof row?.path === "string" && decodeURIComponent(row.path) === core);
  if (found.length > 1) throw Error("Ambiguous primary core");
  if (!found.length) return { kind: "direct", path: core };
  const row = found[0], part = row.parts?.[0];
  if (row.type !== "application/octet-stream" || row.encoding !== "identity" || !Array.isArray(row.parts) || !row.parts.length || !part || !partPattern.test(part.path) || !Number.isSafeInteger(part.bytes) || part.bytes < 1) throw Error("Invalid primary split core");
  return { kind: "split", path: part.path };
}

/** 🧪️ Uses a fresh browser context; no request means no passing recovery evidence. */
export async function runLocalRecoveryV1({ browser, base, manifest, mode = "500", locale = "en-US", timeout = 180000, screenshot }) {
  const target = selectLocalRecoveryTargetV1(manifest), origin = new URL(base).origin;
  if (!origin.startsWith("http://127.0.0.1:") && !origin.startsWith("http://localhost:")) throw Error("A loopback candidate origin is required");
  if (!['500', 'corrupt'].includes(mode) || (mode === "corrupt" && target.kind !== "split")) throw Error("Unsupported recovery fault for this actual route");
  const language = locale.toLowerCase().startsWith("de") ? "de" : locale.toLowerCase().startsWith("en") ? "en" : undefined;
  if (!language) throw Error("English or German recovery locale required");
  const context = await browser.newContext({ locale, viewport: { width: 1440, height: 900 } });
  let failing = true, hits = 0;
  try {
    await context.route(url => url.origin === origin && decodeURIComponent(url.pathname) === target.path, async route => {
      if (!failing) return route.continue();
      hits++;
      if (mode === "500") return route.fulfill({ status: 500, contentType: "text/plain", body: "injected recovery fault" });
      const response = await route.fetch();
      if (!response.ok()) throw Error(`Part source answered ${response.status()}`);
      const body = Buffer.from(await response.body());
      if (!body.length) throw Error("Cannot corrupt an empty part");
      body[0] ^= 1;
      return route.fulfill({ response, body });
    });
    const page = await context.newPage();
    await page.goto(base, { waitUntil: "domcontentloaded", timeout });
    const alert = page.locator("#semio-loader[role=alert]");
    await alert.waitFor({ state: "visible", timeout });
    if (!hits) throw Error("No primary core request was intercepted");
    const message = await alert.innerText();
    if (!message.includes(texts[language].failed)) throw Error(`Unexpected boot failure text: ${message}`);
    const retry = alert.getByRole("button", { name: texts[language].retry, exact: true });
    await retry.waitFor({ state: "visible", timeout });
    if (screenshot) await page.screenshot({ path: screenshot });
    failing = false;
    await Promise.all([page.waitForNavigation({ waitUntil: "domcontentloaded", timeout }), retry.click()]);
    await page.locator("#semio-loader").waitFor({ state: "detached", timeout });
    await page.locator('[id="remodeling.media"]').first().waitFor({ state: "visible", timeout });
    return { target, mode, locale, hits, message, recovered: true };
  } finally { await context.close(); }
}
