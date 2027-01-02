/** 🌿️ Planting schedule for a house garden, with its local flowering calendar. */
import type { ReactElement } from "react";
import type { Asset, Language } from "@teaching/staffage";
import { houseAppearance, housePlantingPlan } from "../../../../../🔨️modules/🗂️catalog/🏠️house/🌳️context/🟦️.ts";
import { getHouseSite, type HousePlantRole } from "../../../../../🔨️modules/🗂️catalog/🏠️house/🌍️context/🟦️.ts";
import type { Translate } from "../../🌐️i18n/🟦️.ts";
import { Disclosure, Section, SectionTitle } from "../../🪟️chrome/🟦️.tsx";
import { DataTable, Row } from "../🧱️tables/🟦️.tsx";

const roles: readonly HousePlantRole[] = ["tree", "shrub", "grass", "flower", "groundcover", "accent"];

/** 🪻 A bilingual planting register with dimensions and source links. */
export function GardenSection({ asset, language, t }: { readonly asset: Asset; readonly language: Language; readonly t: Translate }): ReactElement | null {
  const site = getHouseSite(asset.id);
  if (site === undefined) return null;
  const month = new Intl.DateTimeFormat(language, { month: "short", timeZone: "UTC" });
  const metres = new Intl.NumberFormat(language, { style: "unit", unit: "meter", maximumFractionDigits: 2 });
  const stages = houseAppearance(asset)?.plants;
  const planting = housePlantingPlan(asset.id);
  const progress = new Intl.NumberFormat(language, { style: "percent" });
  const columns = (["role", "positions", "height", "spread", "flowering", "stage"] as const).map((key) => t(`detail.garden.${key}`));
  return (
    <Section aria-labelledby="detail-garden" data-section="garden">
      <SectionTitle id="detail-garden">{t("detail.garden.title")}</SectionTitle>
      <p className="text-sm">{site.garden.scheme[language]}</p>
      <DataTable caption={t("detail.garden.schedule")} head={[t("detail.garden.species"), ...columns]}>
        {roles.map((role) => {
          const plant = site.garden.plants[role];
          const stage = stages?.get(role);
          const positions = planting.filter((entry) => entry.role === role);
          const areas = [...new Map(positions.map((entry) => [entry.zone, entry])).values()];
          const bloom = plant.bloomMonths.map((value) => month.format(new Date(Date.UTC(2024, value - 1, 15)))).join(", ");
          return (
            <Row
              key={role}
              head={<>{plant.name[language]} <i className="block font-normal text-muted-foreground">{plant.scientificName}</i></>}
              cells={[t(`detail.garden.role.${role}`),
                <span key="positions" data-plant-role={role} data-plant-count={positions.length} className="block">
                  {positions.length.toLocaleString(language)}
                  {areas.map(({ zone, zoneName, zoneCode }) => (
                    <span key={zone} className="block text-xs text-muted-foreground" data-plant-zone={zoneCode}>
                      {zoneCode && zoneCode + " · "}{zoneName[language]}
                    </span>
                  ))}
                </span>,
                metres.format(plant.matureHeight), metres.format(plant.matureSpread),
                <span key="bloom" className="inline-flex items-baseline gap-single">
                  <span aria-hidden="true" className="inline-block size-2 shrink-0 rounded-full border border-border" style={{ backgroundColor: plant.flowerColor }} />
                  {bloom}
                </span>,
                stage && <span key="stage" data-foliage={stage.foliage} data-bloom={stage.flowerProgress} className="block min-w-max">
                  <span className="flex items-center gap-single"><span aria-hidden="true" className="inline-block size-2 shrink-0 rounded-full border border-border" style={{ backgroundColor: stage.color }} />{t("detail.garden.foliageNow", { value: progress.format(stage.foliage) })}</span>
                  <span className="block">{t("detail.garden.bloomNow", { value: progress.format(stage.flowerProgress) })}</span>
                </span>]}
            />
          );
        })}
      </DataTable>
      <Disclosure label={t("detail.garden.references")} grouped={false} summaryClassName="min-h-6 text-xs" className="text-xs">
        <ul className="list-disc space-y-single pl-double">
          {site.references.map((reference) => <li key={reference}><a className="break-all underline" href={reference}>{new URL(reference).hostname + new URL(reference).pathname}</a></li>)}
        </ul>
      </Disclosure>
    </Section>
  );
}
