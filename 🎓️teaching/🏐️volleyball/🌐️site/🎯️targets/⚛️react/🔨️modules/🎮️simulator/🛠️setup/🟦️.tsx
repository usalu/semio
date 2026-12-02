/** 🛠️ The setup panel: discipline, system, your role, the start rotation (a mini court you can tap, plus the six rotation buttons) and whether your team serves or receives, with a preview of where you start.
 * Every choice is a real control; the mini court's zones are buttons named by the role that stands there, so the rotation is as reachable by keyboard and screen reader as by finger.
 *
 * @see ../../🖼️board/🟦️.tsx — the tappable zones
 * @see ../../🔌️library/🎬️match/🟦️.ts — the rotation and the player's view
 */
import { useMemo, type ReactElement } from "react";
import { previewOfSetup, rotationFor, systemOf, zoneRoles } from "../../🔌️library/🎬️match/🟦️.ts";
import { COURTS } from "../../🔌️library/📚️catalogs/🟦️.ts";
import { CAMERA_COURTS, zoneCentres } from "../../🔌️library/🎞️timeline/🟦️.ts";
import { NET_HEIGHT_M, isChosen, type Discipline, type NetHeight, type RoleId, type Rotation, type Setup } from "../../🔌️library/🟦️.ts";
import { CourtBoard, type BoardPlayer } from "../../🖼️board/🟦️.tsx";
import { formationPlayers } from "../../🖼️board/🧍️formation/🟦️.ts";
import { Button, Cell, Note, PageFrame, Section, SectionTitle, Segmented } from "../../🪟️chrome/🟦️.tsx";
import { useSite } from "../../🧭️context/🟦️.tsx";
import { formatLength } from "../../🌐️i18n/🟦️.ts";
import { sanitizeSetup } from "../../💾️persistence/🟦️.ts";

const INDOOR_ROLES: readonly RoleId[] = ["S", "OPP", "OH1", "OH2", "MB1", "MB2", "L"];
const BEACH_ROLES: readonly RoleId[] = ["P1", "P2"];

/** 🛠️ The setup page of the simulator. `onStart` begins the session with the chosen setup. */
export function SetupPanel(props: { readonly setup: Setup; readonly onChange: (setup: Setup) => void; readonly onStart: (setup: Setup) => void; readonly resume?: ReactElement }): ReactElement {
  const { t, language, preferences } = useSite();
  const { setup } = props;
  const system = systemOf(setup.discipline);
  const indoor = setup.discipline === "indoor";
  const roles = indoor ? INDOOR_ROLES : BEACH_ROLES;
  const change = (patch: Partial<Setup>): void => props.onChange(sanitizeSetup({ ...setup, ...patch }));
  const roleName = (role: RoleId): string => system.roles.find((candidate) => candidate.id === role)?.name[language] ?? role;
  const preview = useMemo(() => previewOfSetup(setup), [setup]);
  const lineup = useMemo(() => (indoor ? zoneRoles(setup, setup.rotation) : {}), [indoor, setup]);
  const zones = useMemo<BoardPlayer[]>(() => zoneCentres(CAMERA_COURTS.indoor).map((centre) => {
    const role = (lineup as Record<number, RoleId>)[centre.zone]!;
    return { id: `${role}-${centre.zone}`, label: role, x: centre.x, z: centre.z, team: "home" as const, selected: role === setup.role, description: t("setup.zoneRole", { zone: centre.zone, role: roleName(role) }) };
  }), [lineup, setup.role, t, language, system]);
  const beachPlayers = useMemo(() => formationPlayers(system, preview.positions, setup.role, language, preferences.units, t), [system, preview.positions, setup.role, language, preferences.units, t]);
  const free = setup.discipline === "indoor" ? zones : beachPlayers;
  return (
    <PageFrame page="setup" title={t("setup.title")} lede={t("setup.lede")}>
      {props.resume}
      <Section aria-labelledby="setup-who">
        <SectionTitle id="setup-who">{t("setup.who")}</SectionTitle>
        <Segmented label={t("discipline.label")} value={setup.discipline} onChange={(discipline: Discipline) => change({ discipline })} options={[{ value: "indoor", label: t("discipline.indoor") }, { value: "beach", label: t("discipline.beach") }]} />
        <Segmented label={t("setup.net")} value={setup.net} onChange={(net: NetHeight) => change({ net })} options={(["men", "women"] as const).map((net) => ({ value: net, label: t(`setup.net.${net}`, { height: formatLength(NET_HEIGHT_M[net], preferences.units, language) }) }))} />
        <Segmented label={t("setup.system")} value={system.id} onChange={() => undefined} options={[{ value: system.id, label: system.title[language] }]} />
        <Segmented label={t("setup.role")} value={setup.role} onChange={(role) => change({ role })} options={roles.map((role) => ({ value: role, label: role, title: roleName(role), name: roleName(role) }))} />
        <Cell className="text-sm"><span className="font-serif text-base">{roleName(setup.role)}</span>{system.roles.find((candidate) => candidate.id === setup.role)?.job === undefined ? null : <span className="text-muted-foreground"> — {system.roles.find((candidate) => candidate.id === setup.role)!.job![language]}</span>}</Cell>
      </Section>
      <Section aria-labelledby="setup-where">
        <SectionTitle id="setup-where">{t("setup.where")}</SectionTitle>
        <Segmented label={t("setup.rotation")} value={setup.rotation} onChange={(rotation) => change({ rotation: rotation as Rotation })} options={system.rotations.map((entry) => ({ value: entry.id, label: entry.name }))} />
        <Segmented label={t("setup.serving")} value={setup.serving ? "serve" : "receive"} onChange={(value) => change({ serving: value === "serve" })} options={[{ value: "receive", label: t("setup.receiving") }, { value: "serve", label: t("setup.serve") }]} />
        <Segmented label={t("setup.length")} value={setup.bestOf} onChange={(bestOf) => change({ bestOf })} options={([1, 3, 5] as const).map((value) => ({ value, label: t(`setup.length.${value}`) }))} />
        <Cell className="grid items-start gap-double md:grid-cols-[minmax(0,22rem)_1fr]">
          <div className="relative aspect-[9.8/10.6] w-full max-w-[22rem] justify-self-center">
            <CourtBoard
              discipline={setup.discipline}
              half
              label={t("setup.boardLabel", { rotation: system.rotations.find((entry) => entry.id === setup.rotation)?.name ?? "" })}
              players={free}
              {...(indoor ? { zones: { legend: t("setup.tapZone"), items: [1, 2, 3, 4, 5, 6].map((zone) => ({ zone, selected: (lineup as Record<number, RoleId>)[zone] === setup.role, label: t("setup.zoneRole", { zone, role: roleName((lineup as Record<number, RoleId>)[zone]!) }) })), onPick: (zone: number) => { const next = rotationFor(setup, setup.role, zone); if (next !== undefined) change({ rotation: next }); } } } : {})}
            />
          </div>
          <div className="flex min-w-0 flex-col gap-double">
            <h3 className="m-0 font-serif text-base">{t("setup.youStart")}</h3>
            <p role="status" className="m-0 text-sm leading-normal">
              {preview.view.onCourt && preview.view.start !== undefined
                ? t(preview.view.zone === undefined ? "setup.startAtBeach" : "setup.startAt", { zone: String(preview.view.zone ?? ""), depth: formatLength(Math.abs(preview.view.start.x), preferences.units, language), lateral: formatLength(Math.abs(preview.view.start.z), preferences.units, language) })
                : t("setup.offCourt")}
            </p>
            <p className="m-0 max-w-[70ch] text-sm leading-normal text-muted-foreground" lang={language}>{preview.view.explanation[language]}</p>
            {indoor ? <Note>{t("setup.tapHint", { length: formatLength(COURTS.indoor.lengthM, preferences.units, language) })}{setup.net === null ? null : ` ${t("setup.netHint", { net: formatLength(NET_HEIGHT_M[setup.net], preferences.units, language) })}`}</Note> : null}
          </div>
        </Cell>
      </Section>
      <Cell className="flex flex-col gap-single">
        <Button variant="primary" icon="play" className="min-h-11 w-full sm:w-auto" disabled={!isChosen(setup)} aria-describedby={isChosen(setup) ? undefined : "setup-net-required"} onClick={() => props.onStart(setup)}>{t("setup.start")}</Button>
        {isChosen(setup) ? null : <p id="setup-net-required" role="status" className="m-0 text-sm text-muted-foreground">{t("setup.netRequired")}</p>}
      </Cell>
    </PageFrame>
  );
}
