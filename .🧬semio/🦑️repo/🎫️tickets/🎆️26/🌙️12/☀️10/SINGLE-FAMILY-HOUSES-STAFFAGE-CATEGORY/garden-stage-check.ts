/** 🪻 Check the actual garden register for the same site's blooming and dormant snapshots. */
import assert from "node:assert/strict";
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { XMLValidator } from "fast-xml-parser";
import { GardenSection } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🔨️modules/🔬️detail/🌿️garden/🟦️.tsx";
import { translator } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🔨️modules/🌐️i18n/🟦️.ts";
import { DEFAULT_CATALOG_ROOT, loadCatalogFromFiles } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { houseAppearance, housePlantingPlan, withHouseContext } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🌳️context/🟦️.ts";
import { seasonOf } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🎬️cli/🍂️season/🟦️.ts";
import siteProfiles from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🌍️context/🔣️.json";
import type { Asset, Language } from "@teaching/staffage";

function sitePlan(asset: Asset) {
  const drawing = asset.representations["500"];
  assert.equal(drawing.status, "authored");
  const plan = drawing.drawings?.find((entry) => entry.kind === "site-plan");
  assert.ok(plan);
  return plan.geometry;
}

function checkRegister(asset: Asset, language: Language) {
  const placements = housePlantingPlan(asset.id);
  const html = renderToStaticMarkup(createElement(GardenSection, { asset, language, t: translator(language) }));
  assert.equal(XMLValidator.validate(html), true);
  assert.equal([...html.matchAll(/data-foliage="/g)].length, 6);
  assert.ok(html.includes(language === "en" ? "Modeled stage" : "Modellstadium"));
  assert.ok(html.includes(language === "en" ? "Planting positions" : "Pflanzpositionen"));
  const displayed = new Map([...html.matchAll(/data-plant-role="([^"]+)" data-plant-count="(\d+)"/g)].map(([, role, count]) => [role, Number(count)]));
  assert.equal(displayed.size, 6);
  for (const [role, count] of displayed) {
    assert.ok(count > 0);
    assert.equal(count, placements.filter((entry) => entry.role === role).length);
  }
  const zoneCodes = new Set([...html.matchAll(/data-plant-zone="([A-C])"/g)].map(([, code]) => code));
  assert.deepEqual([...zoneCodes].sort(), ["A", "B", "C"]);
  const geometry = sitePlan(asset);
  for (const code of zoneCodes) {
    const marker = geometry.find(({ id }) => id === "planting-zone-" + code.toLowerCase());
    assert.equal(marker?.kind, "text");
    assert.equal(marker.text[language], code);
  }
  return html;
}

const languages = ["en", "de"] as const;
const sites = new Set(Object.keys(siteProfiles));
const { loaded } = await loadCatalogFromFiles(DEFAULT_CATALOG_ROOT, undefined, sites);
assert.deepEqual(new Set(loaded.map(({ asset }) => asset.id)), sites);
const seasons = [1, 4, 7, 10] as const;
for (const { asset } of loaded) {
  const presence = new Set<string>();
  for (const month of seasons) {
    const seasonal = withHouseContext(asset, month);
    const expected = houseAppearance(seasonal)?.plants;
    assert.ok(expected);
    for (const language of languages) {
      const html = checkRegister(seasonal, language);
      const rows = [...html.matchAll(/<tr\b[^>]*>.*?<\/tr>/gs)];
      for (const [role, stage] of expected) {
        const row = rows.find(([content]) => content.includes('data-plant-role="' + role + '"'))?.[0];
        assert.ok(row, asset.id + "/" + language + "/" + month + "/" + role);
        const foliage = Number(row.match(/data-foliage="([^"]+)"/)?.[1]);
        const bloom = Number(row.match(/data-bloom="([^"]+)"/)?.[1]);
        assert.deepEqual([foliage, bloom], [stage.foliage, stage.flowerProgress]);
      }
    }
    presence.add(JSON.stringify([...expected].map(([role, stage]) => [role, stage.foliage, stage.flowerProgress])));
  }
  assert.ok(presence.size > 1, asset.id + " must have visibly distinct seasons");
}
console.log("Bilingual register stage matched 384 plant rows across eight houses and four seasons");

const house = loaded.find(({ asset }) => asset.id === "slope-cantilever-house");
assert.ok(house);
const placements = housePlantingPlan(house.asset.id);
const represented = new Set<string>();
for (const [day, expected] of [[74, 1], [196, 0]] as const) {
  const { asset } = await seasonOf(DEFAULT_CATALOG_ROOT, house, { place: "site", day, anomalyK: 0, rainShare: 1, irrigated: false, shelter: "open" });
  for (const shape of sitePlan(asset)) {
    const match = /^garden-(tree|shrub|grass|flower|groundcover|accent)-(\d+)(?:-trunk)?$/u.exec(shape.id);
    if (match) represented.add(match[1] + "-" + match[2]);
  }
  for (const language of languages) {
    const html = checkRegister(asset, language);
    const bulb = [...html.matchAll(/<tr\b[^>]*>.*?<\/tr>/gs)].find(([row]) => row.includes("Narcissus triandrus"))?.[0];
    assert.ok(bulb);
    const foliage = Number(bulb.match(/data-foliage="([^"]+)"/)?.[1]);
    const bloom = Number(bulb.match(/data-bloom="([^"]+)"/)?.[1]);
    assert.deepEqual([foliage, bloom], [expected, expected]);
    console.log(day, language, foliage, bloom);
  }
}
assert.deepEqual([...represented].sort(), placements.map(({ role, index }) => role + "-" + index).sort());
