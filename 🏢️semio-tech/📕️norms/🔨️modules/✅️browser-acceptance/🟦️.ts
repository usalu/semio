import { serveStaticSite } from "../../../🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import { browserLaunchOptionsV1, launchBrowserV1 } from "../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
import { NORMS_BROWSER_RELEASE_META } from "../📦️assembly/🔏️stamp/🟦️.ts";
import { NORMS_MODULES_ROUTE } from "../🧾️site-catalog/🟦️.ts";
import journey from "../../../../✏️s/🔌️plugins/📕️norm/🧪️tests/🌐️browser/🧫️fixtures/🔣️.json" with { type: "json" };
import heb240 from "../../../../✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/✅️heb240-compliant/snapshot.json" with { type: "json" };
import webEdits from "../../../../✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/🏅️standards/🔖️1/🪆️subsets/✳️any/🎬️scene/🧪️tests/🧫️fixtures/🌍️web-edits/🔣️.json" with { type: "json" };
import schema from "./🧬️schema.json" with { type: "json" };

const policy = schema.definitions.Policy.const;
export const NORMS_BROWSER_MEMORY_MEGABYTES = policy.memoryMegabytes;
const wasm = /\.wasm(?:\.gz\.bin)?(?:[?#]|$)/iu;
const releaseDigest = new RegExp(schema.definitions.CacheReuse.properties.release.pattern);
type Landing = Readonly<{ cards: number; decoded: boolean; wasmRequests: number; errors: readonly string[] }>;
type Pane = Readonly<{ shell: boolean; checks: boolean; errors: readonly string[] }>;
type CacheReuse = Readonly<{ release: string; coldVersions: readonly (string | null)[]; warmRequests: number }>;

/** ✅️ Evaluates the passive, bilingual landing contract. */
export function normsLandingAcceptedV1(value: Landing): boolean {
  return value.cards === policy.variants.length && value.decoded && value.wasmRequests === 0 && value.errors.length === 0;
}

/** ✅️ Evaluates one opened default norm pane. */
export function normsPaneAcceptedV1(value: Pane): boolean {
  return value.shell && value.checks && value.errors.length === 0;
}

/** 🧊️ Checks that the release namespace enables a fresh page to reopen a core from cache. */
export function normsCacheReuseAcceptedV1({ release, coldVersions, warmRequests }: CacheReuse): boolean {
  return releaseDigest.test(release) && coldVersions.length > 0 && coldVersions.every(version => version === release) && warmRequests === 0;
}

/** 📋️ Checks that the opened pane has a settled, nonempty rendered check list. */
export function normsChecksRenderedV1(variant: string): boolean {
  const pane = [...document.querySelectorAll("[data-layered-pane][data-opened]")].find(element => element.getAttribute("data-layered-pane") === variant);
  const checks = pane?.querySelector('[data-surface-window-id$="checks"]');
  return !!checks && !checks.querySelector('[id*="norm-checks.summary.pending"]') && [...checks.querySelectorAll('[role="treeitem"][id*="norm-checks-check-"]')].some(row => !!row.textContent?.trim());
}

type CheckRow = Readonly<{ id: string; label: string; values: readonly string[] }>;

/** 🔄️ Requires a changed utilisation on the same named result row. */
export function normsRecalculatedV1(before: readonly CheckRow[], after: readonly CheckRow[]): boolean {
  return before.some(first => first.values.length > 0 && after.some(next => next.id === first.id && next.label === first.label && next.values.length > 0 && JSON.stringify(next.values) !== JSON.stringify(first.values)));
}

/** ⚖️ Compares one named check with the authored rounded utilisation values. */
export function normsAuthoredResultAcceptedV1(before: readonly CheckRow[], after: readonly CheckRow[], title: string, initial: number, edited: number): boolean {
  const matches = (row: CheckRow, ratio: number) => row.label === title && row.values.length === 1 && Number(row.values[0]!.replace(/\s*%$/u, "")) === Math.round(ratio * 100);
  return before.some(first => matches(first, initial) && after.some(next => next.id === first.id && matches(next, edited)));
}

/** 📊️ Reads the settled visible result rows of the opened pane. */
export function normsCheckRowsV1(variant: string): CheckRow[] {
  const pane = [...document.querySelectorAll("[data-layered-pane][data-opened]")].find(element => element.getAttribute("data-layered-pane") === variant);
  const checks = pane?.querySelector('[data-surface-window-id$="checks"]');
  if (!checks || checks.querySelector('[id*="norm-checks.summary.pending"]')) return [];
  return [...checks.querySelectorAll<HTMLElement>('[role="treeitem"][id*="norm-checks-check-"]')].filter(row => row.getClientRects().length > 0).flatMap(row => {
    const text = row.querySelector('[data-slot="tree-label"]')?.textContent?.trim() ?? "", match = text.match(/^[^\d]*?(\d+(?:[.,]\d+)?\s?%)\s+\S+\s+(.+)$/u);
    return row.id && match ? [{ id: row.id, label: match[2]!.trim(), values: [match[1]!] }] : [];
  });
}

/** 🧾️ Reads an active example acknowledgement from the shell picker. */
export function normsExampleCommittedV1({ selector, expected, after }: Readonly<{ selector: string; expected: string; after: number }>): boolean {
  const picker = document.querySelector<HTMLElement>(selector), sequence = Number(picker?.dataset.commitSequence);
  return picker?.textContent?.trim() === expected && Number.isSafeInteger(sequence) && sequence > 0 && sequence > after;
}

/** 🎯️ Selects the full release gate or its focused EN 1993 journey. */
export function normsAcceptanceSelectionV1(selection?: string): Readonly<{ locales: readonly (typeof policy.locales)[number][]; variants: readonly string[] }> {
  if (selection === undefined) return { locales: policy.locales, variants: policy.variants };
  if (selection === "en1993") return { locales: [], variants: [selection] };
  throw Error(`Unknown Norms acceptance selection: ${selection}`);
}

/** 🌐️ Opens the staged site locally and checks its landing and each default application. */
export async function acceptNormsSiteV1(directory: string, options: Readonly<{ signal?: AbortSignal; progress?: (message: string) => void; selection?: string }> = {}): Promise<void> {
  const signal = options.signal, selected = normsAcceptanceSelectionV1(options.selection);
  signal?.throwIfAborted();
  const { server, url } = await serveStaticSite(directory);
  let browser: Awaited<ReturnType<typeof launchBrowserV1>> | undefined;
  const cancel = () => { void browser?.close().catch(() => {}); };
  signal?.addEventListener("abort", cancel, { once: true });
  try {
    signal?.throwIfAborted();
    const launch = browserLaunchOptionsV1();
    const args = launch.args.map(arg => arg === "--enable-features=Vulkan,WebGPU" ? "--enable-features=Vulkan,WebGPU,WebAssemblyJSPI" : arg);
    browser = await launchBrowserV1({ ...launch, args });
    signal?.throwIfAborted();
    for (const locale of selected.locales) {
      options.progress?.(`Checking landing ${locale.locale}`);
      const context = await browser.newContext({ locale: locale.locale, viewport: { width: 1200, height: 630 } });
      try {
        const page = await context.newPage(), requests: string[] = [], errors: string[] = [];
        page.on("request", request => requests.push(request.url()));
        page.on("pageerror", error => errors.push(error.message));
        await page.goto(url, { waitUntil: "domcontentloaded" });
        const skip = page.getByText(locale.skip, { exact: true });
        if (await skip.waitFor({ state: "visible", timeout: 5000 }).then(() => true, () => false)) await skip.click();
        const overview = page.locator(`[data-layered-overlay][aria-label="${locale.heading}"]`);
        await overview.waitFor({ timeout: 30000 });
        if (locale.locale === "de-DE") await page.getByRole("button", { name: /Eurocode 4 öffnen: Verbundtragwerke/u }).waitFor();
        await page.getByText("Eurocode 4", { exact: true }).first().hover();
        await page.waitForFunction(() => [...document.querySelectorAll<HTMLImageElement>('img[src$=".webp"]')].some(image => image.complete && image.naturalWidth > 0));
        await page.waitForTimeout(1000);
        const observation = { cards: await overview.locator("[data-layered-card]").count(), decoded: true, wasmRequests: requests.filter(request => wasm.test(request)).length, errors };
        if (!normsLandingAcceptedV1(observation)) throw Error(`${locale.locale}: landing acceptance failed: ${JSON.stringify(observation)}`);
        signal?.throwIfAborted();
        options.progress?.(`Landing ${locale.locale} accepted`);
      } finally { await context.close(); }
    }
    for (const variant of selected.variants) {
      signal?.throwIfAborted();
      options.progress?.(`Opening default ${variant}`);
      const context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 } });
      try {
        const checkCache = variant === policy.cacheReuseVariant;
        const cores: (string | null)[] = [];
        if (checkCache) await context.route(request => decodeURIComponent(request.pathname).includes(`/${NORMS_MODULES_ROUTE}/`) && request.pathname.endsWith(".wasm.gz.bin"), async route => {
          cores.push(new URL(route.request().url()).searchParams.get("v"));
          await route.continue();
        });
        const open = async () => {
          const page = await context.newPage(), errors: string[] = [];
          page.on("pageerror", error => errors.push(error.message));
          page.on("response", response => {
            const path = decodeURIComponent(new URL(response.url()).pathname);
            if (response.status() >= 400 && !(response.status() === 404 && path.endsWith("/🧾️receipt.json"))) errors.push(`${response.status()} ${response.url()}`);
          });
          await page.goto(url, { waitUntil: "domcontentloaded" });
          const release = checkCache ? await page.locator(`meta[name="${NORMS_BROWSER_RELEASE_META}"]`).evaluateAll(elements => elements[0]?.getAttribute("content") ?? null) : null;
          const skip = page.getByText("Skip", { exact: true });
          if (await skip.waitFor({ state: "visible", timeout: 5000 }).then(() => true, () => false)) await skip.click();
          await page.locator(`[data-layered-card="${variant}"] button`).click();
          const pane = page.locator(`[data-layered-pane="${variant}"][data-opened]`);
          await pane.locator("[data-shell-ready]").first().waitFor({ state: "attached", timeout: 120000 });
          await pane.locator('[data-surface-window-id$="checks"]').first().waitFor({ state: "attached", timeout: 30000 });
          if (policy.renderedChecksVariants.includes(variant)) await page.waitForFunction(normsChecksRenderedV1, variant, { timeout: 120000 });
          if (variant === "en1993") {
            options.progress?.("Checking EN 1993 input and results");
            const pickerSelector = `[data-layered-pane=${JSON.stringify(variant)}][data-opened] [id=${JSON.stringify(journey.example.picker)}]`, picker = page.locator(pickerSelector);
            let previous = Number(await picker.getAttribute("data-commit-sequence") ?? 0);
            const optionsForPicker = async () => {
              await picker.click();
              const listbox = await picker.getAttribute("aria-controls");
              if (!listbox) throw Error("EN 1993 example picker has no listbox");
              return page.getByRole("listbox").and(page.locator(`[id=${JSON.stringify(listbox)}]`)).getByRole("option");
            };
            const commit = async (option: ReturnType<typeof page.getByRole>, after: number) => {
              const expected = (await option.innerText()).trim();
              await option.click();
              await page.waitForFunction(normsExampleCommittedV1, { selector: pickerSelector, expected, after }, { timeout: 30000 });
              return Number(await picker.getAttribute("data-commit-sequence"));
            };
            let optionsList = await optionsForPicker(), target = optionsList.and(page.locator(`[data-value=${JSON.stringify(journey.example.id)}]`));
            if (await target.getAttribute("aria-selected") === "true" && previous > 0) {
              const expected = (await target.innerText()).trim();
              await page.waitForFunction(normsExampleCommittedV1, { selector: pickerSelector, expected, after: 0 }, { timeout: 30000 });
              await picker.press("Escape");
            } else {
              if (await target.getAttribute("aria-selected") === "true") {
                const alternative = optionsList.and(page.locator(`:not([data-value=${JSON.stringify(journey.example.id)}]):not([data-value="__none__"]):not([aria-disabled="true"])`)).first();
                previous = await commit(alternative, previous);
                optionsList = await optionsForPicker();
                target = optionsList.and(page.locator(`[data-value=${JSON.stringify(journey.example.id)}]`));
              }
              await commit(target, previous);
            }
            const memberSelector = `[data-layered-pane=${JSON.stringify(variant)}][data-opened] [data-surface-window-id$="outliner"] [role="treeitem"][id$=${JSON.stringify(":" + journey.member.idSuffix)}]`, member = page.locator(memberSelector);
            await member.click({ timeout: 30000 });
            await page.waitForFunction(selector => document.querySelector(selector)?.getAttribute("aria-selected") === "true", memberSelector, { timeout: 15000 });
            const field = pane.locator('[data-surface-window-kind-id$="-properties"], [data-surface-window-kind-id$=".properties"]').getByRole("spinbutton", { name: /^Length L \([^)]+\)$/u });
            await field.waitFor({ timeout: 15000 });
            const settled = async (accept: (rows: CheckRow[]) => boolean) => {
              const deadline = Date.now() + journey.utilisation.settleMs;
              let last = "", count = 0;
              while (Date.now() < deadline) {
                signal?.throwIfAborted();
                const rows = await page.evaluate(normsCheckRowsV1, variant), current = JSON.stringify(rows);
                count = rows.length > 0 && accept(rows) && current === last ? count + 1 : 0;
                if (count >= 2) return rows;
                last = current;
                await page.waitForTimeout(500);
              }
              throw Error(`EN 1993 results did not settle: ${last}`);
            };
            const initial = heb240.members.find(row => row.id === journey.member.idSuffix)?.length, edit = webEdits.find(row => row.edit.collection === "members" && row.edit.field === "length");
            const witness = edit?.rows.find(row => row[0] === "en1993.7.sls.sls-char-q-imposed");
            if (!edit || !witness || typeof witness[1] !== "number" || typeof witness[3] !== "number") throw Error("EN 1993 authored SLS witness missing");
            const before = await settled(rows => rows.some(row => row.label === "SLS deflection" && row.values.length === 1 && Number(row.values[0]!.replace(/\s*%$/u, "")) === Math.round(witness[1] as number * 100)));
            const oldValue = await field.inputValue(), name = await field.getAttribute("aria-label"), factor = name === "Length L (mm)" ? 1000 : name === "Length L (m)" ? 1 : 0;
            if (!factor || initial === undefined || Number(oldValue) !== initial * factor) throw Error(`EN 1993 unexpected initial length ${oldValue} (${name})`);
            const expected = String(edit.edit.value * factor);
            await field.press("ControlOrMeta+A");
            await field.pressSequentially(expected);
            await field.press("Enter");
            await page.waitForFunction(({ variant, expected }) => [...document.querySelectorAll<HTMLInputElement>(`[data-layered-pane=${JSON.stringify(variant)}][data-opened] input[aria-label^="Length L ("]`)].some(input => Number(input.value) === expected), { variant, expected: Number(expected) }, { timeout: 15000 });
            const newValue = await field.inputValue(), after = await settled(rows => normsAuthoredResultAcceptedV1(before, rows, "SLS deflection", witness[1] as number, witness[3] as number));
            options.progress?.(`EN 1993 length ${oldValue} → ${newValue}; results ${JSON.stringify({ before, after })}`);
          }
          const observation = { shell: true, checks: true, errors };
          if (!normsPaneAcceptedV1(observation)) throw Error(`${variant}: pane acceptance failed: ${JSON.stringify(observation)}`);
          await page.close();
          return release;
        };
        const release = await open();
        if (release !== null) {
          const coldVersions = cores.splice(0);
          if (await open() !== release) throw Error(`${variant}: browser release changed between opens`);
          const observation = { release, coldVersions, warmRequests: cores.length };
          if (!normsCacheReuseAcceptedV1(observation)) throw Error(`${variant}: core cache acceptance failed: ${JSON.stringify(observation)}`);
          options.progress?.(`Release core reused for ${variant} in a fresh page`);
        }
        signal?.throwIfAborted();
        options.progress?.(`Default ${variant} accepted`);
      } finally { await context.close(); }
    }
  } finally {
    signal?.removeEventListener("abort", cancel);
    try { await browser?.close(); } finally { await new Promise<void>((done, reject) => server.close(error => error ? reject(error) : done())); }
  }
}
