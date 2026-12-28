/** 🏠️ The building data of a house: gross floor area, site, a room schedule per storey, cantilevers, pipes and features.
 * @see ../../../../../🧬️schema/🟦️.ts — `Building` */
import type { ReactElement } from "react";
import { formatNumber } from "@teaching/staffage";
import type { Building } from "@teaching/staffage";
import { useArchive } from "../../🧭️context/🟦️.tsx";
import { length } from "../../📏️measure/🟦️.ts";
import { CardGrid, CardGridCell, Section, SectionTitle, Tag } from "../../🪟️chrome/🟦️.tsx";
import { DataTable, Fact, FactList, Row } from "../🧱️tables/🟦️.tsx";

/** 🏠️ The building section of a house's page. */
export function BuildingSection({ building }: { readonly building: Building }): ReactElement {
  const { t, language } = useArchive();
  const area = (value: number): string => `${formatNumber(value, 2, language)} m²`;
  const storeyName = (id: string): string => building.storeys.find((storey) => storey.id === id)?.title[language] ?? id;
  return (
    <Section aria-labelledby="detail-building" data-section="building">
      <SectionTitle id="detail-building">{t("detail.building.title")}</SectionTitle>
      <FactList>
        <Fact term={t("detail.building.grossArea")}>{area(building.grossFloorAreaM2)}</Fact>
        <Fact term={t("detail.building.site")}>{t(`building.terrain.${building.site.terrain}`)}{building.site.slopePercent === 0 ? "" : ` ${formatNumber(building.site.slopePercent, 0, language)} %`} · {t(`building.access.${building.site.access}`)}</Fact>
        {building.court === undefined ? null : <Fact term={t("detail.building.court")}>{t(`building.sport.${building.court.sport}`)} · {length(building.court.lengthM, language)} × {length(building.court.widthM, language)} · {t("detail.building.fence", { height: length(building.court.fenceHeightM, language) })}</Fact>}
        {building.features.length === 0 ? null : <Fact term={t("detail.building.features")}><span className="flex flex-wrap gap-single">{building.features.map((feature) => <Tag key={feature}>{t(`building.feature.${feature}`)}</Tag>)}</span></Fact>}
      </FactList>
      <CardGrid minColumn="18rem">
        {building.storeys.map((storey) => {
          const rooms = storey.layout?.rooms ?? [];
          return rooms.length === 0 ? null : (
            <CardGridCell key={storey.id} data-storey={storey.id}>
              <DataTable className="w-full" caption={t("detail.building.storey", { storey: storey.title[language], level: formatNumber(storey.floorLevelM, 2, language), height: formatNumber(storey.heightM, 2, language) })} head={[t("detail.building.room"), t("detail.building.area")]}>
                {rooms.map((room) => <Row key={room.id} head={room.title[language]} cells={[area(room.areaM2)]} />)}
                <Row head={<strong>{t("detail.building.total")}</strong>} cells={[<strong key="total">{area(rooms.reduce((sum, room) => sum + room.areaM2, 0))}</strong>]} />
              </DataTable>
            </CardGridCell>
          );
        })}
      </CardGrid>
      {building.cantilevers.length === 0 ? null : (
        <DataTable caption={t("detail.building.cantilevers")} head={[t("detail.building.cantileverStorey"), t("detail.building.span"), t("detail.building.structure"), t("detail.building.roof")]}>
          {building.cantilevers.map((cantilever) => <Row key={cantilever.id} head={storeyName(cantilever.storey)} cells={[length(cantilever.spanM, language), t(`building.structure.${cantilever.structure}`), t(`building.roof.${cantilever.roof}`)]} />)}
        </DataTable>
      )}
      {building.pipes.length === 0 ? null : (
        <DataTable caption={t("detail.building.pipes")} head={[t("detail.building.pipe"), t("detail.building.colour"), t("detail.building.diameter")]}>
          {building.pipes.map((pipe) => <Row key={pipe.id} head={t(`building.pipe.${pipe.role}`)} cells={[pipe.ral === undefined ? pipe.colour[language] : `${pipe.colour[language]} · RAL ${pipe.ral.replace(/^RAL\s*/u, "")}`, length(pipe.outerDiameterM, language)]} />)}
        </DataTable>
      )}
    </Section>
  );
}
