/** 🛤️ Boots the dev CAD react prototype and drives one real interaction per family: preview before commit, commit, undo, in both locales. */
import { readFileSync } from "node:fs";
import type { TimeTravelScenarioV1 } from "@semio-tech/framework/time-travel/testing/scenario";
import { page, currentLocale, mod } from "@semio-tech/framework/time-travel/testing/state";
import { evalSafe, waitUntil, shot } from "@semio-tech/framework/time-travel/testing/page";
import { consoleRows } from "@semio-tech/framework/time-travel/testing/console";
import { verdict } from "@semio-tech/framework/time-travel/testing/report";
import { uiChromeTranslationBundles } from "@semio-tech/ui/i18n";
import matrix from "./🧫️witness/🔣️.json" with { type: "json" };

type Family = (typeof matrix.families)[number];
type Step = { pick: number[] } | { entry: string } | { choice: string };
type Identities = { meshes: string[]; instances: string[] };
type Host = Identities & { rect: { x: number; y: number; w: number; h: number }; selected: string[]; preview: number; previewLane: string | null };
type Chrome = { input: { x: number; y: number; w: number; h: number; value: string } | null; heading: string | null; hud: string | null };
type Pose = string | null;

const origin = (port: number) => `http://127.0.0.1:${port}/?plugin=${matrix.variant}&role=editor&example=${matrix.example}`;
const label = (family: Family): string => (JSON.parse(readFileSync(new URL(`../../${matrix.assetRoot}/${family.asset}`, import.meta.url), "utf8")) as { label: { native: Record<string, string> } }).label.native[currentLocale];
/** 🌐️ The pane chrome copy of the current locale, read from the UI's own i18n bundle so the battery cannot drift from the app. */
const chromeCopy = () => {
  const ui = uiChromeTranslationBundles[currentLocale].translation.ui;
  const levels = (entry: { label: { normal: string; beginner: string } }) => [entry.label.normal, entry.label.beginner];
  return [...levels(ui.windowSearch.action), ...levels(ui.windowSearch.actionActive)];
};
const draftOf = (text: string): string => text.replace(/\s+/gu, "");
/** 🪪️ Compares unordered renderer identity multisets, including repeated mesh IDs. */
export const sameIdentities = (left: Identities, right: Identities): boolean =>
  (["meshes", "instances"] as const).every(lane => JSON.stringify([...left[lane]].sort()) === JSON.stringify([...right[lane]].sort()));
/** ➕️ Requires a new object ID without losing an existing visible instance. */
export const hasNewInstance = (before: Identities, after: Identities): boolean => {
  const remaining = [...after.instances];
  for (const id of before.instances) { const index = remaining.indexOf(id); if (index < 0) return false; remaining.splice(index, 1); }
  return remaining.some(id => !before.instances.includes(id));
};


/** 🔭️ Reads the surface's observable lanes: pane rect, meshes, instances, selection and the engagement preview. */
const host = (surface: string): Promise<Host | null> => evalSafe((id) => {
  const element = document.querySelector(`[data-surface-id="${id}"]`);
  if (!element) return null;
  const parse = (name: string) => { try { return JSON.parse(element.getAttribute(name) ?? "null"); } catch { return null; } };
  const rect = element.getBoundingClientRect();
  const meshRows = parse("data-meshes-json"), instanceRows = parse("data-instances-json");
  if (!Array.isArray(meshRows) || !Array.isArray(instanceRows) || ![...meshRows, ...instanceRows].every(row => typeof row?.id === "string" && row.id.length > 0)) return null;
  const preview = (parse("data-engagement-preview-json") ?? []).filter((item: { role?: string; kind?: string }) => item.role === "preview" && item.kind !== "label");
  return { rect: { x: rect.x, y: rect.y, w: rect.width, h: rect.height }, meshes: meshRows.map(row => row.id), instances: instanceRows.map(row => row.id), selected: parse("data-guest-selection-json")?.selectedIds ?? [], preview: preview.length, previewLane: JSON.stringify(preview) };
}, null as Host | null, surface);

/** 🧭️ Reads one object's pose and mesh head so a transform is observable without knowing the guest document. */
const pose = (surface: string, id: string): Promise<Pose> => evalSafe((arg) => {
  const element = document.querySelector(`[data-surface-id="${arg.surface}"]`);
  const read = (name: string) => { try { return JSON.parse(element?.getAttribute(name) ?? "[]"); } catch { return []; } };
  const instance = read("data-instances-json").find((item: { id: string }) => item.id === arg.id);
  const positions = read("data-meshes-json").find((item: { id: string }) => item.id === arg.id)?.data?.positions ?? [];
  return JSON.stringify({ instance: instance ? [instance.position, instance.rotation, instance.scale] : null, head: positions.slice(0, 6).map((value: number) => Number(value).toFixed(3)) });
}, null as Pose, { surface, id });

/** 🪟️ Reads the pane's own engagement chrome: the Action line, the step heading and the HUD, in either locale. */
const chrome = (surface: string): Promise<Chrome | null> => evalSafe((arg) => {
  const body = document.querySelector(`[data-surface-id="${arg.id}"]`)?.closest('[data-slot="window-body"]');
  if (!body) return null;
  const input = Array.from(body.querySelectorAll<HTMLInputElement>('[data-slot="window-search-body"] input')).find(node => arg.actionLine.includes(node.placeholder));
  const rect = input?.getBoundingClientRect();
  return { input: rect && input ? { x: rect.x, y: rect.y, w: rect.width, h: rect.height, value: input.value } : null, heading: body.querySelector('[data-slot="engagement-step-heading"]')?.textContent?.trim() ?? null, hud: (body.querySelector<HTMLElement>('[data-slot="engagement"]')?.innerText ?? "").replace(/\s+/gu, " ").slice(0, 300) || null };
}, null as Chrome | null, { id: surface, actionLine: chromeCopy() });

/** 🎛️ Opens the requested overlay on the surface's own window. */
async function openOverlay(surface: string, overlay: "search" | "engagement"): Promise<void> {
  const toggle = await evalSafe((arg) => {
    const body = document.querySelector(`[data-surface-id="${arg.surface}"]`)?.closest('[data-slot="window-body"]');
    const button = body?.querySelector(`[data-slot="window-${arg.overlay}-overlay"] [data-slot="window-pane-chrome-toggle"][aria-expanded="false"]`);
    const rect = button?.getBoundingClientRect();
    return rect ? { x: rect.x + rect.width / 2, y: rect.y + rect.height / 2 } : null;
  }, null as { x: number; y: number } | null, { surface, overlay });
  if (toggle) await page.mouse.click(toggle.x, toggle.y);
}

/** 🔎️ Returns the Action line from the separate Search overlay. */
async function actionLine(surface: string) {
  await openOverlay(surface, "search");
  const current = await waitUntil(() => chrome(surface), value => value?.input != null, 15000, 300);
  return current.value?.input ?? null;
}

/** ⌨️ Clicks the Action line and types a value, re-typing while the guest echo truncates a fast draft. */
async function type(surface: string, text: string): Promise<boolean> {
  for (let attempt = 0; attempt < 3; attempt++) {
    const input = await actionLine(surface);
    if (!input) return false;
    await page.mouse.click(input.x + input.w / 2, input.y + input.h / 2);
    await page.keyboard.press(`${mod}+a`);
    if (text === "" && input.value !== "") await page.keyboard.press("Backspace");
    if (text !== "") await page.keyboard.type(text, { delay: 40 });
    const echoed = await waitUntil(() => chrome(surface), value => value?.input?.value === text, 4000, 200);
    if (echoed.ok) {
      if (text !== "") await page.waitForTimeout(500);
      return true;
    }
  }
  return false;
}

/** 🔘️ Selects an authored possible by its event ID through the pane’s Action autocomplete. */
async function choose(surface: string, choice: string): Promise<boolean> {
  const input = await actionLine(surface);
  if (!input) return false;
  const toggle = await evalSafe(id => {
    const body = document.querySelector('[data-surface-id="' + CSS.escape(id) + '"]')?.closest('[data-slot="window-body"]');
    const button = body?.querySelector('[data-slot="search-possibles-toggle"][aria-expanded="false"]');
    const rect = button?.getBoundingClientRect();
    return rect ? { x: rect.x + rect.width / 2, y: rect.y + rect.height / 2 } : null;
  }, null as { x: number; y: number } | null, surface);
  if (toggle) await page.mouse.click(toggle.x, toggle.y);
  const option = await waitUntil(() => evalSafe(id => {
    const selector = '[data-slot="search-autocomplete"] [cmdk-item][data-value="' + CSS.escape(id) + '"]';
    const rect = document.querySelector(selector)?.getBoundingClientRect();
    return rect && rect.width && rect.height ? { x: rect.x + rect.width / 2, y: rect.y + rect.height / 2 } : null;
  }, null as { x: number; y: number } | null, choice), value => value !== null, 8000, 200);
  if (!option.value) return false;
  await page.mouse.click(option.value.x, option.value.y);
  return true;
}

/** 👆️ Waits for the ground preview and the guest's acknowledgement of the pick. */
async function pick(surface: string, at: number[], fallback: Host["rect"]) {
  let preview = 0;
  let target: string | null = null;
  let before: string | null = null;
  let after: string | null = null;
  let acknowledged = false;
  for (const offset of [0, 0.02, -0.02]) {
    const previous = await host(surface);
    const rect = previous?.rect ?? fallback;
    const x = rect.x + rect.w * (at[0] + offset);
    const y = rect.y + rect.h * (at[1] + offset);
    await page.mouse.move(x, y, { steps: 4 });
    const hovered = await waitUntil(() => host(surface), value => (value?.preview ?? 0) > 0 && value?.previewLane !== previous?.previewLane, 1500, 150);
    preview = Math.max(preview, hovered.value?.preview ?? 0);
    const hit = await waitUntil(() => evalSafe(({ x, y }) => {
      const node = document.elementFromPoint(x, y);
      return { slot: node?.getAttribute("data-slot") ?? node?.tagName ?? null, surface: node?.closest("[data-surface-id]")?.getAttribute("data-surface-id") ?? null };
    }, null as { slot: string | null; surface: string | null } | null, { x, y }), value => value?.surface === surface, 2500, 200);
    target = hit.value?.slot ?? null;
    if (!hit.ok) continue;
    before = (await chrome(surface))?.hud ?? null;
    await page.mouse.click(x, y, { delay: 80 });
    const advanced = await waitUntil(() => chrome(surface), value => value != null && value.hud !== before, 4500, 250);
    after = advanced.value?.hud ?? null;
    acknowledged = advanced.ok;
    if (acknowledged) break;
  }
  return { preview, target, before, after, acknowledged };
}

/** 🧪️ Runs one interaction through its draft, steps, commit and undo, asserting each observable lane. */
async function family(spec: Family): Promise<void> {
  const name = `${spec.family}-${spec.id}`;
  const ready = await waitUntil(() => host(spec.surface), value => value != null && value.rect.w > 0 && value.rect.h > 0, 15000, 300);
  const before = ready.value;
  if (!ready.ok || !before) {
    verdict(`${name}-surface-mounted`, false, { surface: spec.surface });
    return;
  }
  const typed = await type(spec.surface, "");
  await page.keyboard.press("Escape");
  await openOverlay(spec.surface, "engagement");
  await page.waitForTimeout(800);
  let moved: string | null = null;
  let poseBefore: Pose = null;
  if (spec.outcome === "pose") {
    for (const [fx, fy] of (spec as { preSelect: number[][] }).preSelect) {
      await page.mouse.click(before.rect.x + before.rect.w * fx, before.rect.y + before.rect.h * fy);
      const selected = await waitUntil(() => host(spec.surface), value => (value?.selected.length ?? 0) > 0, 3000, 200);
      if (selected.ok) { moved = selected.value!.selected[0]; break; }
    }
    verdict(`${name}-object-selected`, moved !== null, { surface: spec.surface });
    if (moved === null) return;
    poseBefore = await pose(spec.surface, moved);
  }
  const text = label(spec);
  const drafted = await type(spec.surface, draftOf(text));
  const resting = await chrome(spec.surface);
  await page.keyboard.press("Enter");
  const status = (value: Chrome | null | undefined) => value?.heading ?? value?.hud;
  const started = await waitUntil(() => chrome(spec.surface), value => status(value) != null && status(value) !== status(resting), 8000, 300);
  verdict(`${name}-session-started`, typed && drafted && started.ok, { label: text, locale: currentLocale, before: status(resting), hud: started.value?.hud, typed, drafted });
  await shot(`${name}-started`);
  const picks: Awaited<ReturnType<typeof pick>>[] = [];
  const steps = spec.steps as Step[];
  for (const [index, step] of steps.entries()) {
    if ("pick" in step) picks.push(await pick(spec.surface, step.pick, before.rect));
    else if ("choice" in step) {
      const prior = status(await chrome(spec.surface));
      const chosen = await choose(spec.surface, step.choice);
      const advanced = await waitUntil(() => chrome(spec.surface), value => status(value) != null && status(value) !== prior, 10000, 300);
      verdict(`${name}-choice-advanced`, chosen && advanced.ok, { choice: step.choice, before: prior, after: status(advanced.value) });
    } else {
      const input = await type(spec.surface, step.entry);
      const prior = status(await chrome(spec.surface));
      await page.keyboard.press("Enter");
      if ("pick" in (steps[index + 1] ?? {})) {
        const advanced = await waitUntil(() => chrome(spec.surface), value => status(value) != null && status(value) !== prior, 10000, 300);
        verdict(`${name}-entry-advanced`, input && advanced.ok, { entry: step.entry, before: prior, after: status(advanced.value) });
      } else {
        await page.waitForTimeout(1800);
        if (!input) verdict(`${name}-entry-typed`, false, { entry: step.entry });
      }
    }
  }
  verdict(`${name}-preview-visible-before-commit`, picks.some(({ preview }) => preview > 0), { picks });
  verdict(`${name}-picks-acknowledged`, picks.length > 0 && picks.every(({ acknowledged }) => acknowledged), { picks });
  const committed = await waitUntil(async () => {
    const now = await host(spec.surface);
    if (!now) return false;
    return spec.outcome === "new-object" ? hasNewInstance(before, now) : (await pose(spec.surface, moved!)) !== poseBefore;
  }, Boolean, 15000, 500);
  verdict(`${name}-committed`, committed.ok, { outcome: spec.outcome, meshesBefore: before.meshes, meshesAfter: (await host(spec.surface))?.meshes });
  await shot(`${name}-committed`);
  if (!committed.ok) {
    verdict(`${name}-undo-reverts-commit`, false, { commitObserved: false });
    await page.keyboard.press("Escape");
    return;
  }
  await page.mouse.click(before.rect.x + before.rect.w * 0.95, before.rect.y + 4);
  await page.keyboard.press("Escape");
  await page.keyboard.press(`${mod}+z`);
  const undone = await waitUntil(async () => {
    const now = await host(spec.surface);
    if (!now) return false;
    return spec.outcome === "new-object" ? sameIdentities(before, now) : (await pose(spec.surface, moved!)) === poseBefore;
  }, Boolean, 15000, 500);
  verdict(`${name}-undo-reverts-commit`, undone.ok, { meshes: before.meshes });
  await shot(`${name}-undone`);
}

/** 🚀️ Requires every CAD surface mounted and no console fault or page error for the current locale. */
async function boot(): Promise<void> {
  const mounted = await waitUntil(() => evalSafe((ids) => ids.filter(id => document.querySelector(`[data-surface-id="${id}"]`) !== null), [] as string[], [...matrix.surfaces]), found => found.length === matrix.surfaces.length, 90000, 1000);
  verdict("cad-surfaces-mounted", mounted.ok, { expected: matrix.surfaces, mounted: mounted.value });
  await shot("boot");
}

/** 🧹️ Closes the journey by requiring a console free of error lines in the current locale; only the harness's known dev-serve noise is exempt. */
const NOISE = /favicon|Download the React DevTools|\[stale\]|staged plugin module|transform freshness/iu;
async function consoleClean(): Promise<void> {
  const errors = consoleRows.filter(row => row.locale === currentLocale && (row.type === "pageerror" || row.type === "error" && !NOISE.test(row.text)));
  verdict("console-free-of-errors", errors.length === 0, { count: errors.length, errors: errors.slice(0, 5).map(row => row.text.slice(0, 300)) });
}

const steps: Record<number, () => Promise<void>> = { 1: boot };
matrix.families.forEach((spec, index) => { steps[index + 2] = () => family(spec); });
const numbers = Object.keys(steps).map(Number);

/** 🧭️ The cad-owned scenario drives real controls: the Action line, ground picks, typed entries and the history chord. */
export const timeTravelScenarioV1: TimeTravelScenarioV1<Record<string, never>> = {
  variant: matrix.variant,
  defaultServes: { react: origin(matrix.ports.react), wgpu: origin(matrix.ports.wgpu) },
  bootWindowPrefix: "cad-",
  editorNumbers: [],
  paletteQuery: { en: "Box", de: "Quader" },
  stepNumbers: numbers,
  order: numbers,
  steps,
  context: () => ({}),
  prepare: async () => null,
  beforeStep: async () => {},
  afterSteps: consoleClean,
  diagnostics: async () => ({ hosts: await Promise.all(matrix.surfaces.map(async surface => [surface, await host(surface)])) }),
  exploreInventory: async () => ({ matrix }),
};
