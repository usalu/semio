/** 🔄️ The systems page: the rotation system of a discipline, rotation by rotation, with the formation of each phase on a half-court board and the reason for every role's spot.
 * @see ../🔌️library/📚️catalogs/🟦️.ts — the system catalog
 * @see ../🖼️board/🟦️.tsx — the board */
import { useEffect, useMemo, useState, type ReactElement } from "react";
import { useSite } from "../🧭️context/🟦️.tsx";
import { loadSystem, type System } from "../🔌️library/📚️catalogs/🟦️.ts";
import { simulatorHash } from "../🗺️routing/🟦️.ts";
import type { RoleId, Rotation } from "../🔌️library/🟦️.ts";
import { CourtBoard } from "../🖼️board/🟦️.tsx";
import { formationPlayers } from "../🖼️board/🧍️formation/🟦️.ts";
import { Bar, ButtonLink, Cell, Notice, PageFrame, Section, SectionTitle, Segmented } from "../🪟️chrome/🟦️.tsx";
import { routePath, useAddress, type Route } from "../🗺️routing/🟦️.ts";

/** 🔄️ The systems page of a route. */
export function SystemsPage(props: { readonly route: Extract<Route, { page: "systems" }> }): ReactElement {
  const { t, language, preferences } = useSite();
  const { navigate } = useAddress();
  const discipline = props.route.discipline ?? "indoor";
  const [system, setSystem] = useState<System | null>(null);
  const [failed, setFailed] = useState(false);
  const [rotation, setRotation] = useState(1);
  const [phase, setPhase] = useState<"receive" | "serve">("receive");
  const [role, setRole] = useState<RoleId | null>(null);
  useEffect(() => {
    let live = true;
    setSystem(null);
    setFailed(false);
    setRotation(1);
    setRole(null);
    loadSystem(discipline).then((loaded) => live && setSystem(loaded), () => live && setFailed(true));
    return () => void (live = false);
  }, [discipline]);
  const current = system?.rotations.find((candidate) => candidate.id === rotation);
  const formation = current === undefined ? undefined : current[phase];
  const players = useMemo(() => (system === null || formation === undefined ? [] : formationPlayers(system, formation, role, language, preferences.units, t)), [system, formation, role, language, preferences.units, t]);
  const roles = system?.roles.filter((candidate) => formation !== undefined && candidate.id in formation) ?? [];
  const shown = role === null ? roles[0]?.id ?? null : role;
  const why = current === undefined || shown === null ? undefined : current.why[phase][shown];
  const kind = system?.roles.find((candidate) => candidate.id === shown);
  return (
    <PageFrame page="systems" title={system === null ? t("systems.title") : system.title[language]} lede={system === null ? t("systems.lede") : system.summary[language]}>
      <Segmented label={t("discipline.label")} value={discipline} onChange={(next) => navigate(routePath({ page: "systems", discipline: next }))} options={[{ value: "indoor", label: t("discipline.indoor") }, { value: "beach", label: t("discipline.beach") }]} />
      {failed ? <Notice kind="error" title={t("state.failed")} /> : null}
      {system === null && !failed ? <Notice kind="loading" title={t("state.loading")} /> : null}
      {system === null ? null : (
        <>
          <Segmented label={t("systems.rotation")} value={rotation} onChange={setRotation} options={system.rotations.map((entry) => ({ value: entry.id, label: entry.name }))} />
          <Segmented label={t("systems.phase")} value={phase} onChange={setPhase} options={[{ value: "receive", label: t("phase.receive") }, { value: "serve", label: t("phase.serve") }]} />
          <Section aria-labelledby="systems-board">
            <SectionTitle id="systems-board">{`${current?.name ?? ""} · ${t(`phase.${phase}`)}`}</SectionTitle>
            <Cell className="grid items-start gap-double p-double md:grid-cols-[minmax(0,26rem)_1fr]">
              <div className="aspect-[9.8/10.6] w-full max-w-[26rem] justify-self-center">
                <CourtBoard discipline={discipline} half label={t("systems.boardLabel", { rotation: current?.name ?? "", phase: t(`phase.${phase}`) })} players={players} />
              </div>
              <div className="flex min-w-0 flex-col gap-double">
                <Segmented label={t("systems.role")} value={shown} onChange={setRole} options={roles.map((entry) => ({ value: entry.id, label: entry.id, title: entry.name[language], name: entry.name[language] }))} />
                {kind === undefined ? null : <h3 className="m-0 font-serif text-lg">{kind.name[language]}</h3>}
                {kind?.job === undefined ? null : <p className="m-0 max-w-[70ch] text-sm leading-normal text-muted-foreground">{kind.job[language]}</p>}
                {why === undefined ? null : <p className="m-0 max-w-[70ch] text-sm leading-normal" lang={language}>{why[language]}</p>}
              </div>
            </Cell>
            <Bar below="never">
              {shown === null ? null : <ButtonLink grouped href={simulatorHash({ setup: { discipline, net: null, role: shown, rotation: Math.min(rotation, discipline === "beach" ? 2 : 6) as Rotation, serving: phase === "serve", bestOf: 1 }, commands: [] })} icon="play" variant="primary">{t("action.showInSimulator")}</ButtonLink>}
            </Bar>
          </Section>
        </>
      )}
    </PageFrame>
  );
}
