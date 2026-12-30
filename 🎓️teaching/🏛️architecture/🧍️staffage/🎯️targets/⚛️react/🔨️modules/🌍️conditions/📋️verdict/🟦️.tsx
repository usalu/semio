/** 📋️ Can it stand here: the verdict in words with every reason and number, the hardiness zone, when to plant, the site the plant wants, its origin and sources.
 *
 * @see ../../../../../🔨️modules/🌸️phenology/🌍️suitability/🟦️.ts — the judgement
 */
import { useMemo, type ReactElement } from "react";
import { formatNumber } from "@teaching/staffage";
import type { Habitat } from "../../../../../🧬️schema/🌱️habitat/🟦️.ts";
import { useArchive } from "../../🧭️context/🟦️.tsx";
import { Cell } from "../../🪟️chrome/🟦️.tsx";
import { dateText, type Conditions } from "../🟦️.ts";
import type { Engine } from "../🪝️season/🟦️.ts";
import { VERDICT_MARKS } from "../🗺️map/🟦️.tsx";

/** 🧮️ The habitat value each violated limit is read from. */
const LIMIT_PATHS: Readonly<Record<string, string>> = { hardiness: "climate.hardinessC", chill: "climate.chillDays", warmth: "climate.warmthK", "summer-cool": "climate.warmestMonthC", "summer-hot": "climate.warmestMonthC", "rain-low": "climate.precipitationMm", "rain-high": "climate.precipitationMm", indoor: "indoor" };

/** 🤏️ The quiet mark of a value nobody read in a source. */
function Estimate({ of, habitat }: { readonly of: string; readonly habitat: Habitat }): ReactElement | null {
  const { t } = useArchive();
  return habitat.estimates.includes(of) ? <span data-estimate={of} className="ml-single text-[0.6rem] uppercase tracking-wide text-muted-foreground">{t("season.estimate")}</span> : null;
}

/** 📋️ The card. */
export function VerdictCard({ conditions, engine, habitat }: { readonly conditions: Conditions; readonly engine: Engine; readonly habitat: Habitat }): ReactElement | null {
  const { t, language } = useArchive();
  const { place, weather } = conditions;
  const verdict = useMemo(() => (engine.stations().length === 0 ? null : engine.verdictFor(habitat, place, weather)), [engine, habitat, place, JSON.stringify(weather)]);
  if (verdict === null) return null;
  const { site } = habitat;
  const range = (low: number, high: number, digits: number, unit: string): string => `${formatNumber(low, digits, language)}–${formatNumber(high, digits, language)}${unit === "" ? "" : ` ${unit}`}`;
  const windows = habitat.planting.map((way) => ({ way, spans: verdict.plantingDays.filter((span) => span.planting === way.id) }));
  const facts: readonly (readonly [string, string, string])[] = [
    [t("season.hardinessZone"), verdict.hardinessZone, ""],
    [t("season.light"), t(`season.light.${site.light}`), "site.light"],
    [t("season.moisture"), t(`season.moisture.${site.moisture}`), "site.moisture"],
    [t("season.soil"), site.soil[language], "site.soil"],
    [t("season.ph"), range(site.ph[0], site.ph[1], 1, ""), "site.ph"],
    [t("season.spacing"), `${formatNumber(site.spacingM, 1, language)} m`, "site.spacingM"],
    [t("season.elevationRange"), range(site.elevationM[0], site.elevationM[1], 0, "m"), "site.elevationM"],
    [t("season.species"), `${habitat.species} (${habitat.family})`, "species"],
    [t("season.origin"), habitat.origin[language], "origin"],
  ];
  return (
    <>
      <Cell className="flex-col items-stretch">
        <p role="status" data-verdict={verdict.verdict} className="m-0 flex items-center gap-single text-sm font-semibold">
          <span aria-hidden="true" className="inline-block size-3 shrink-0" style={{ background: VERDICT_MARKS[verdict.verdict].colour }} />
          {t(`season.verdict.${verdict.verdict}`)}
        </p>
        {verdict.reasons.length === 0 ? null : (
          <ul className="m-0 list-disc pl-4 text-xs">
            {verdict.reasons.map((reason) => <li key={reason.code} data-reason={reason.code}>{reason.message[language]}<Estimate of={LIMIT_PATHS[reason.code] ?? ""} habitat={habitat} /></li>)}
          </ul>
        )}
        {site.notes[language] === "" ? null : <p className="m-0 text-xs text-muted-foreground">{site.notes[language]}</p>}
      </Cell>
      <Cell className="flex-col items-stretch">
        <p className="m-0 text-[0.65rem] uppercase tracking-wide text-muted-foreground">{t("season.plantingDays")}<Estimate of="planting" habitat={habitat} /></p>
        {verdict.plantingDays.length === 0 ? <p className="m-0 text-xs">{t("season.plantingNone")}</p> : (
          <ul className="m-0 list-none p-0 text-xs">
            {windows.filter(({ spans }) => spans.length > 0).map(({ way, spans }) => (
              <li key={way.id}>{way.title[language]}: <span className="font-mono">{spans.map((span) => `${dateText(span.from, language, "short")} – ${dateText(span.to, language, "short")}`).join(", ")}</span></li>
            ))}
          </ul>
        )}
      </Cell>
      <Cell>
        <dl className="m-0 grid w-full grid-cols-[max-content_1fr] gap-x-3 gap-y-1 text-xs">
          {facts.map(([name, value, path]) => (
            <div key={name} className="contents">
              <dt className="text-muted-foreground">{name}</dt>
              <dd className="m-0 min-w-0 break-words">{value}<Estimate of={path} habitat={habitat} /></dd>
            </div>
          ))}
        </dl>
      </Cell>
      <Cell className="flex-col items-stretch">
        <p className="m-0 text-[0.65rem] uppercase tracking-wide text-muted-foreground">{t("season.sources")}</p>
        <ul className="m-0 list-none p-0 text-xs">
          {habitat.references.map((reference) => <li key={reference.id} className="break-words">{reference.url === undefined ? reference.citation : <a href={reference.url} target="_blank" rel="noreferrer" className="underline">{reference.citation}</a>}</li>)}
        </ul>
      </Cell>
    </>
  );
}
