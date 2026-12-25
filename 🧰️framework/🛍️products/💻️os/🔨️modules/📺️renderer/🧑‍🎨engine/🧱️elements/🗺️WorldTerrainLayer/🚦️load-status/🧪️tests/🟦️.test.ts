import { expect, test } from "vitest";
import Ajv from "ajv";
import { createInstance } from "i18next";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import fixture from "./🔣️.json" with { type: "json" };
import { createTerrainStatusStore, parseTerrainPick, terrainLoadNotice, type TerrainLoadStatus } from "../🟦️.ts";

const validate = new Ajv().compile(schema);

const resources = {
  en: {
    loading: "Loading terrain: {{loaded, number}} of {{total, number}} tiles.",
    retrying_one: "Retrying {{count, number}} tile.",
    retrying_other: "Retrying {{count, number}} tiles.",
    failed_one: "{{count, number}} of {{total, number}} terrain tiles could not be loaded. Retry to load them.",
    failed_other: "{{count, number}} of {{total, number}} terrain tiles could not be loaded. Retry to load them.",
    stopped: "Terrain loading stopped: {{loaded, number}} of {{total, number}} tiles.",
  },
  de: {
    loading: "Gelände wird geladen: {{loaded, number}} von {{total, number}} Kacheln.",
    retrying_one: "{{count, number}} Kachel wird erneut geladen.",
    retrying_other: "{{count, number}} Kacheln werden erneut geladen.",
    failed_one: "{{count, number}} von {{total, number}} Geländekacheln konnte nicht geladen werden. Zum Nachladen erneut versuchen.",
    failed_other: "{{count, number}} von {{total, number}} Geländekacheln konnten nicht geladen werden. Zum Nachladen erneut versuchen.",
    stopped: "Laden des Geländes abgebrochen: {{loaded, number}} von {{total, number}} Kacheln.",
  },
};

test("every status yields the fixture notice in English and German", () => {
  for (const row of fixture.notices) {
    const status = row.status as TerrainLoadStatus;
    expect(validate(status), row.id).toBe(true);
    for (const locale of ["en", "de"] as const) {
      expect(terrainLoadNotice(status, locale), `${row.id} ${locale}`).toEqual({ ...row[locale], retry: row.retry, cancel: row.cancel });
    }
  }
});

test("i18next renders the same tile counts and plurals", async () => {
  const i18n = createInstance();
  await i18n.init({ lng: "en", fallbackLng: false, resources: { en: { translation: resources.en }, de: { translation: resources.de } }, interpolation: { escapeValue: false } });
  for (const row of fixture.notices) {
    const status = row.status as TerrainLoadStatus;
    if (status.kind !== "tiles" || status.total === 0 || status.pick || status.strokeLimited) continue;
    for (const locale of ["en", "de"] as const) {
      const t = i18n.getFixedT(locale);
      const { total, loaded, failed, retrying, stopped } = status;
      const progress = loaded + failed >= total ? "" : stopped ? t("stopped", { loaded, total }) : [t("loading", { loaded, total }), retrying ? t("retrying", { count: retrying }) : ""].filter(Boolean).join(" ");
      expect(progress, `${row.id} ${locale}`).toBe(row[locale].progress);
      expect(failed ? t("failed", { count: failed, total }) : "", `${row.id} ${locale}`).toBe(row[locale].alert);
    }
  }
});

test("an unknown locale reads every language", () => {
  expect(terrainLoadNotice({ kind: "failed", failure: "engine" }, "fr")?.alert).toBe("The terrain view could not be started. Try again. | Die Geländeansicht konnte nicht gestartet werden. Erneut versuchen.");
  expect(terrainLoadNotice({ kind: "engine" }, "de-CH")?.progress).toBe("Geländeansicht wird geladen…");
});

test("an unreadable pick result is told apart from a miss", () => {
  for (const row of fixture.picks) expect(parseTerrainPick(row.raw), row.id).toEqual(row.invalid ? undefined : (row.result as never));
});

test("the store notifies changes once and only its bound owner clears it", () => {
  const store = createTerrainStatusStore();
  let notified = 0;
  let retries = 0;
  store.subscribe(() => ++notified);
  const first = store.bind({ retry: () => ++retries, cancel: () => undefined });
  store.publish({ kind: "engine" });
  store.publish({ kind: "engine" });
  expect(notified).toBe(1);
  const second = store.bind({ retry: () => (retries += 10), cancel: () => undefined });
  first();
  expect(store.get()).toEqual({ kind: "engine" });
  store.retry();
  expect(retries).toBe(10);
  second();
  expect(store.get()).toBeNull();
});
