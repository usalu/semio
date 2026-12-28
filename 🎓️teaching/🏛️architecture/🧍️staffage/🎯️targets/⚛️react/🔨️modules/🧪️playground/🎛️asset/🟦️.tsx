import { nextPhaseFraction, phaseFractionAt } from "../🎞️timeline/🟦️.ts";
/** 🎛️ The controls of the selected placement, the same in all three playgrounds: its pose or clip, where it stands and how it turns, and how it plays on the shared timeline (pause, scrub, loop, speed, start, length, clip offset).
 *
 * Playing and pausing are per placement: pausing freezes the placement at its current clip time (`holdS`) whatever the timeline does, scrubbing sets that time, playing releases it. Every edit is one event of the store and is announced; a pose or clip the asset no longer has (after a new revision of the asset) is named and the default is played instead.
 *
 * @see ../🎞️timeline/🟦️.ts — the rules the controls edit
 * @see ../🎞️timeline/🖼️panel/🟦️.tsx — the same windows on the timeline
 */
import type { Point } from "../🚶️movement/🟦️.ts";
import { appendWaypoint } from "../🚶️movement/📍️waypoint/🟦️.ts";
import { useLayoutEffect, useMemo, useRef, type ReactElement } from "react";
import { formatNumber } from "@teaching/staffage";
import type { Asset } from "@teaching/staffage";
import { useClock, type StaffageClock } from "../../⏱️clock/🟦️.ts";
import { useArchive } from "../../🧭️context/🟦️.tsx";
import { Bar, Button, CheckField, Cell, Column, Note, Notice, NumberField, SelectField, SliderField, cn } from "../../🪟️chrome/🟦️.tsx";
import { TRACK_LIMITS, wrapYaw, type Placement, type Selection, type Track } from "../../💾️persistence/🟦️.ts";
import { namedPoses } from "../../🔎️search/🟦️.ts";
import { RATES } from "../../⏯️transport/🟦️.tsx";
import { clipOf, isMissing, motionCompatibility, placementPlaybackPatch, playable, routeClips, routeDuration, routeQuery } from "../🎞️timeline/🟦️.ts";

const pickValue = (pick: Selection | null): string => (pick === null ? "default" : pick.kind === "pose" ? `pose:${pick.pose}` : `clip:${pick.clip}`);
const pickFrom = (value: string): Selection | null => (value === "default" ? null : value.startsWith("pose:") ? { kind: "pose", pose: value.slice(5) } : { kind: "clip", clip: value.slice(5) });

/** 🐢️ The speeds a placement can play at. */
export const SPEEDS = [...RATES, 4] as const;

/** 🎛️ The panel of one placement; `change` is one edit with its status text. */
export function AssetPanel(props: {
  readonly placement: Placement;
  readonly asset: Asset | undefined;
  readonly title: string;
  readonly clock: StaffageClock;
  readonly timelineS: number;
  readonly lengthM: number;
  readonly depthM: number;
  readonly mirrorAllowed: boolean;
  readonly change: (patch: Partial<Omit<Placement, "id">>, text: string) => void;
  readonly move: (position: Partial<Point>) => void;
  readonly duplicate: () => void;
  readonly remove: () => void;
}): ReactElement {
  const { placement, asset, title, clock, timelineS, lengthM, depthM, mirrorAllowed, change, move, duplicate, remove } = props;
  const { t, language } = useArchive();
  const panel = useRef<HTMLElement>(null);
  const phaseFocus = useRef<{ readonly placement: string; readonly at: number } | null>(null);
  useLayoutEffect(() => {
    const target = phaseFocus.current;
    if (target === null) return;
    if (target.placement !== placement.id) { phaseFocus.current = null; return; }
    const clip = panel.current?.querySelector<HTMLSelectElement>(`[data-phase-start="${target.at}"] select`);
    if (clip !== undefined && clip !== null) {
      phaseFocus.current = null;
      clip.focus();
    }
  }, [placement.id, placement.phases]);
  const phases = placement.phases ?? [];
  const newPhaseAt = nextPhaseFraction(phases);
  const newPhaseClip = asset?.clips[0];
  const addPhase = (): void => {
    if (newPhaseAt === null || newPhaseClip === undefined) return;
    phaseFocus.current = { placement: placement.id, at: newPhaseAt };
    const next = [...phases, { at: newPhaseAt, clip: newPhaseClip.id }].sort((a, b) => a.at - b.at);
    const position = new Intl.NumberFormat(language, { style: "percent", maximumFractionDigits: 0 }).format(newPhaseAt);
    change({ phases: next }, t("playground.phase.addedAt", { position }));
  };
  const state = useClock(clock)!;
  const automatic = placement.autoTiming === true && (placement.path?.length ?? 0) > 0;
  const fallbackPhases = useMemo(() => asset === undefined || !automatic ? [] : routeClips(asset, placement, placement.pick, timelineS).filter((phase) => phase.timing === "fallback"), [asset, automatic, placement, timelineS]);
  const facingProblems = asset === undefined || (placement.path?.length ?? 0) === 0 ? [] : routeClips(asset, placement, placement.pick, timelineS).filter((window) => window.timing !== "dwell").flatMap((window) => {
    const status = motionCompatibility(asset, clipOf(asset, playable(asset, window.pick)), window.facing);
    return status === "matched" ? [] : [{ at: window.at, status }];
  });
  const query = asset === undefined ? null : routeQuery(asset, placement, placement.pick, state.timeS, timelineS);
  const clipS = query?.kind === "clip" ? asset?.clips.find((clip) => clip.id === query.clip)?.durationS ?? 0 : 0;
  const selectedTime = placement.holdS !== null && placement.holdRouteS !== undefined ? placement.holdRouteS : state.timeS;
  const dwell = asset !== undefined && routeClips(asset, placement, placement.pick, timelineS).some((window) => window.timing === "dwell" && selectedTime >= window.startS && selectedTime < window.endS);
  const clipTime = query?.kind === "clip" && clipS > 0 ? (placement.loop && !dwell ? query.timeS % clipS : Math.min(query.timeS, clipS)) : 0;
  const missing = asset !== undefined && isMissing(asset, placement.pick);
  const seconds = (value: number): string => `${formatNumber(value, 2, language)} s`;
  const patch = (next: Partial<Track>, text: string): void => change(next, text);
  const options = [{ value: "default", label: t("playground.pick.default") }, ...(asset === undefined ? [] : namedPoses(asset)).map((pose) => ({ value: `pose:${pose.id}`, label: `${t("playground.pick.pose")}: ${pose.title[language]}` })), ...(asset?.clips ?? []).map((clip) => ({ value: `clip:${clip.id}`, label: `${t("playground.pick.clip")}: ${clip.title[language]}` }))];
  const known = new Set(options.map((option) => option.value));
  const value = pickValue(placement.pick);
  return (
    <Column ref={panel} as="section" aria-label={t("playground.selected", { title })} data-asset-panel={placement.id}>
      <Cell><h2 className="m-0 text-sm font-semibold">{title}</h2></Cell>
      {missing ? <Notice kind="unavailable" compact title={t("playground.asset.missing", { pick: value.slice(value.indexOf(":") + 1) })} /> : null}
      <Bar below="tablet">
        <SelectField label={t("playground.pick")} value={known.has(value) ? value : "default"} onChange={(next) => change({ pick: pickFrom(next), holdS: null, holdRouteS: undefined }, t("playground.said.picked"))} options={options} />
        <NumberField label={t("playground.x")} unit="m" step={0.05} value={placement.xM} onChange={(xM) => xM !== null && move({ xM })} />
        <NumberField label={t("playground.z")} unit="m" step={0.05} value={placement.zM} onChange={(zM) => zM !== null && move({ zM })} />
      </Bar>
      <Bar below="tablet">
        <NumberField label={t("playground.yaw")} unit="°" step={5} min={-180} max={180} value={placement.yawDeg} onChange={(yawDeg) => yawDeg !== null && change({ yawDeg }, t("playground.said.turned", { title, yaw: formatNumber(wrapYaw(yawDeg), 0, language) }))} />
        <CheckField label={t("playground.mirror")} disabled={!mirrorAllowed} checked={placement.mirrored} onChange={(mirrored) => change({ mirrored }, t("playground.said.mirrored"))} />
      </Bar>
      <Cell className="py-single"><h3 className="m-0 text-xs font-semibold">{language === "de" ? "Bewegungsweg" : "Movement path"}</h3></Cell>
      {(placement.path ?? []).map((point, index) => {
        const update = (patch: Partial<typeof point>): void => change({ path: (placement.path ?? []).map((entry, i) => i === index ? { ...entry, ...patch } : entry) }, language === "de" ? "Wegpunkt geändert" : "Waypoint changed");
        return <Bar key={index} below="tablet">
          <NumberField label={`${language === "de" ? "Wegpunkt" : "Waypoint"} ${index + 1} X`} unit="m" step={0.05} min={0} max={lengthM} value={point.xM} onChange={(xM) => xM !== null && update({ xM: Math.min(lengthM, Math.max(0, xM)) })} />
          <NumberField label={`${language === "de" ? "Wegpunkt" : "Waypoint"} ${index + 1} Z`} unit="m" step={0.05} min={-depthM / 2} max={depthM / 2} value={point.zM} onChange={(zM) => zM !== null && update({ zM: Math.min(depthM / 2, Math.max(-depthM / 2, zM)) })} />
          <Button grouped disabled={index === 0} aria-label={`${language === "de" ? "Wegpunkt nach oben" : "Move waypoint up"} ${index + 1}`} onClick={() => { const path = [...(placement.path ?? [])]; [path[index - 1], path[index]] = [path[index]!, path[index - 1]!]; change({ path }, language === "de" ? "Wegpunkt verschoben" : "Waypoint moved"); }}>↑</Button>
          <Button grouped disabled={index === (placement.path?.length ?? 0) - 1} aria-label={`${language === "de" ? "Wegpunkt nach unten" : "Move waypoint down"} ${index + 1}`} onClick={() => { const path = [...(placement.path ?? [])]; [path[index + 1], path[index]] = [path[index]!, path[index + 1]!]; change({ path }, language === "de" ? "Wegpunkt verschoben" : "Waypoint moved"); }}>↓</Button>
          <Button grouped icon="trash-2" aria-label={`${language === "de" ? "Wegpunkt entfernen" : "Remove waypoint"} ${index + 1}`} onClick={() => change({ path: (placement.path ?? []).filter((_, i) => i !== index) }, language === "de" ? "Wegpunkt entfernt" : "Waypoint removed")}>{language === "de" ? "Entfernen" : "Remove"}</Button>
        </Bar>;
      })}
      <Bar><Button grouped icon="plus" onClick={() => {
        const previous = placement.path?.[placement.path.length - 1] ?? placement;
        const point = { xM: previous.xM + (previous.xM + 1 <= lengthM ? 1 : -Math.min(1, previous.xM)), zM: previous.zM };
        change(appendWaypoint(placement, asset, point), t("playground.path.added"));
      }}>{language === "de" ? "Wegpunkt hinzufügen" : "Add waypoint"}</Button></Bar>
      <Bar below="tablet">
        <SelectField label={language === "de" ? "Ausrichtung beim Fahren" : "Travel facing"} value={placement.facing ?? "automatic"} onChange={(facing) => change({ facing: facing === "backward" ? "backward" : facing === "forward" ? "forward" : "automatic" }, language === "de" ? "Fahrtrichtung geändert" : "Travel facing changed")} options={[{ value: "automatic", label: language === "de" ? "Automatisch" : "Automatic" }, { value: "forward", label: language === "de" ? "Vorwärts" : "Forward" }, { value: "backward", label: language === "de" ? "Rückwärts" : "Backward" }]} />
        <CheckField label={language === "de" ? "Automatische Wegzeit" : "Automatic travel time"} checked={placement.autoTiming === true} onChange={(autoTiming) => change({ autoTiming, ...(autoTiming && placement.speedMS === undefined ? { speedMS: 1.4 } : {}) }, language === "de" ? "Automatische Wegzeit geändert" : "Automatic travel time changed")} />
        <NumberField label={language === "de" ? "Weggeschwindigkeit" : "Travel speed"} unit="m/s" min={0.05} max={100} step={0.1} value={placement.speedMS ?? 1.4} onChange={(speedMS) => speedMS !== null && speedMS > 0 && change({ speedMS }, language === "de" ? "Weggeschwindigkeit geändert" : "Travel speed changed")} />
      </Bar>
      <Note className="text-[0.65rem]">{language === "de" ? "Automatisch folgt der bekannten Bewegungsrichtung; sonst wird vorwärts ausgerichtet." : "Automatic follows known clip motion; otherwise the actor faces forward."}</Note>
      {phases.map((phase, index) => <Bar key={index} data-phase-start={phase.at} below="tablet">
        <NumberField
          key={placement.id}
          label={`${language === "de" ? "Phase ab Weganteil" : "Phase starts at path fraction"} ${index + 1}`}
          min={0.01} max={0.99} step={0.05} value={phase.at}
          validate={(value) => {
            if (value === null || value < 0.01 || value > 0.99) return t("playground.phase.fractionRange");
            return phaseFractionAt(placement.phases ?? [], index, value) === null ? t("playground.phase.fractionOccupied") : null;
          }}
          onChange={(value) => {
            const at = value === null ? null : phaseFractionAt(placement.phases ?? [], index, value);
            if (at !== null && at !== phase.at) change({ phases: (placement.phases ?? []).map((entry, i) => i === index ? { ...entry, at } : entry) }, language === "de" ? "Phase geändert" : "Phase changed");
          }}
        />
        <SelectField label={`${language === "de" ? "Animationsclip" : "Animation clip"} ${index + 1}`} value={phase.clip} onChange={(clip) => change({ phases: (placement.phases ?? []).map((entry, i) => i === index ? { ...entry, clip } : entry) }, language === "de" ? "Phase geändert" : "Phase changed")} options={(asset?.clips ?? []).map((clip) => ({ value: clip.id, label: clip.title[language] }))} />
        <SelectField label={`${language === "de" ? "Ausrichtung der Phase" : "Phase facing"} ${index + 1}`} value={phase.facing ?? "inherit"} onChange={(facing) => change({ phases: (placement.phases ?? []).map((entry, i) => { if (i !== index) return entry; const { facing: _facing, ...rest } = entry; return facing === "inherit" ? rest : { ...rest, facing: facing === "backward" ? "backward" as const : facing === "forward" ? "forward" as const : "automatic" as const }; }) }, language === "de" ? "Phasenausrichtung geändert" : "Phase facing changed")} options={[{ value: "inherit", label: language === "de" ? "Wegausrichtung" : "Route facing" }, { value: "automatic", label: language === "de" ? "Automatisch" : "Automatic" }, { value: "forward", label: language === "de" ? "Vorwärts" : "Forward" }, { value: "backward", label: language === "de" ? "Rückwärts" : "Backward" }]} />
        <Button grouped icon="trash-2" aria-label={`${language === "de" ? "Phase entfernen" : "Remove phase"} ${index + 1}`} onClick={() => change({ phases: (placement.phases ?? []).filter((_, i) => i !== index) }, language === "de" ? "Phase entfernt" : "Phase removed")}>{language === "de" ? "Entfernen" : "Remove"}</Button>
      </Bar>)}
      <Bar><Button grouped icon="plus" disabled={newPhaseClip === undefined || newPhaseAt === null} onClick={addPhase}>{language === "de" ? "Clipphase hinzufügen" : "Add clip phase"}</Button></Bar>
      {(placement.dwells ?? []).map((dwell, index) => {
        const update = (patch: Partial<typeof dwell>): void => change({ dwells: (placement.dwells ?? []).map((entry, i) => i === index ? { ...entry, ...patch } : entry) }, language === "de" ? "Warteaktion geändert" : "Wait action changed");
        return <Bar key={index} below="tablet">
          <NumberField label={`${language === "de" ? "Warten bei Weganteil" : "Wait at path fraction"} ${index + 1}`} min={0} max={1} step={0.05} value={dwell.at} onChange={(at) => at !== null && update({ at: Math.max(0, Math.min(1, at)) })} />
          <SelectField label={`${language === "de" ? "Warteaktion" : "Wait action"} ${index + 1}`} value={dwell.clip} onChange={(clip) => update({ clip })} options={(asset?.clips ?? []).map((clip) => ({ value: clip.id, label: clip.title[language] }))} />
          <SelectField label={`${language === "de" ? "Wartedauer" : "Wait duration"} ${index + 1}`} value={dwell.durationS === null ? "authored" : "custom"} onChange={(mode) => update({ durationS: mode === "authored" ? null : asset?.clips.find((clip) => clip.id === dwell.clip)?.durationS ?? 1 })} options={[{ value: "authored", label: language === "de" ? "Cliplänge" : "Clip duration" }, { value: "custom", label: language === "de" ? "Eigene Dauer" : "Custom duration" }]} />
          {dwell.durationS === null ? null : <NumberField label={`${language === "de" ? "Eigene Wartedauer" : "Custom wait duration"} ${index + 1}`} unit="s" min={0.01} max={3600} step={0.1} value={dwell.durationS} onChange={(durationS) => durationS !== null && durationS > 0 && update({ durationS: Math.min(3600, durationS) })} />}
          <Button grouped icon="trash-2" aria-label={`${language === "de" ? "Warteaktion entfernen" : "Remove wait action"} ${index + 1}`} onClick={() => change({ dwells: (placement.dwells ?? []).filter((_, i) => i !== index) }, language === "de" ? "Warteaktion entfernt" : "Wait action removed")}>{language === "de" ? "Entfernen" : "Remove"}</Button>
        </Bar>;
      })}
      <Bar><Button grouped icon="plus" disabled={(asset?.clips.length ?? 0) === 0} onClick={() => { const clip = asset?.clips[0]; if (clip !== undefined) change({ dwells: [...(placement.dwells ?? []), { at: 0.5, clip: clip.id, durationS: null }] }, language === "de" ? "Warteaktion hinzugefügt" : "Wait action added"); }}>{language === "de" ? "Warteaktion hinzufügen" : "Add wait action"}</Button></Bar>
      <Note className="text-[0.65rem]">{language === "de" ? "Eine eigene Wartedauer kürzt den Clip oder hält sein letztes Bild." : "A custom wait duration trims the clip or holds its final pose."}</Note>
      {facingProblems.length === 0 ? null : <Note className="text-[0.65rem]">{language === "de" ? "Bewegungsrichtung unbekannt oder entgegengesetzt bei" : "Clip motion is unknown or opposite to the selected facing at"} {new Intl.ListFormat(language).format([...new Set(facingProblems.map(({ at }) => `${formatNumber(at * 100, 0, language)}%`))])}. {language === "de" ? "Eine passende Geschwindigkeit kann nicht zugesichert werden." : "Speed matching cannot be guaranteed."}</Note>}
      <Note className="text-[0.65rem]">{t("playground.path.timingHelp")}</Note>
      {fallbackPhases.length === 0 ? null : <Note className="text-[0.65rem]">{t("playground.path.timingFallback", { sections: new Intl.ListFormat(language).format(fallbackPhases.map(({ at }) => `${formatNumber(at * 100, 0, language)}%`)) })}</Note>}
      <Cell className="py-single"><h3 className="m-0 text-xs font-semibold">{t("playground.asset.playback")}</h3></Cell>
      <Bar below="tablet">
        <Button grouped icon={placement.holdS === null ? "pause" : "play"} disabled={clipS <= 0} aria-pressed={placement.holdS !== null} onClick={() => change(placementPlaybackPatch(asset, placement, state.timeS, timelineS), t(placement.holdS === null ? "playground.asset.said.paused" : "playground.asset.said.playing", { title }))}>
          {t(placement.holdS === null ? "playground.asset.pauseOne" : "playground.asset.playOne", { title })}
        </Button>
        <CheckField label={t("playground.asset.loop")} checked={placement.loop} disabled={clipS <= 0} onChange={(loop) => patch({ loop }, t("playground.asset.said.loop", { title, state: t(loop ? "settings.on" : "settings.off") }))} />
        <SelectField label={t("playground.asset.speed")} value={String(placement.speed)} disabled={clipS <= 0} onChange={(speed) => patch({ speed: Number(speed) }, t("playground.asset.said.speed", { title, speed: formatNumber(Number(speed), 2, language) }))} options={[...(SPEEDS as readonly number[]).includes(placement.speed) ? [] : [placement.speed], ...SPEEDS].map((speed) => ({ value: String(speed), label: `${formatNumber(speed, speed < 1 ? 2 : 0, language)}×` }))} />
      </Bar>
      <Cell className="px-double py-single">
        <SliderField label={t("playground.asset.scrub")} value={clipTime} min={0} max={Math.max(clipS, 0.001)} step={1 / 30} text={clipS <= 0 ? t("playground.asset.noTime") : `${seconds(clipTime)} / ${seconds(clipS)}`} onChange={(next) => {
          if (clipS <= 0) return;
          const held = placement.holdS === null ? placementPlaybackPatch(asset, placement, state.timeS, timelineS) : placement;
          const cycleStart = placement.loop && !dwell && held.holdRouteS !== undefined ? Math.floor((held.holdS ?? 0) / clipS) * clipS : 0;
          change({ holdS: cycleStart + next, holdRouteS: held.holdRouteS }, t("playground.asset.said.scrubbed", { title, time: seconds(next) }));
        }} />
      </Cell>
      <Bar below="tablet">
        <NumberField label={t("playground.asset.start")} unit="s" step={0.1} min={0} max={TRACK_LIMITS.startS.max} value={placement.startS} onChange={(startS) => startS !== null && patch({ startS }, t("playground.timeline.said.start", { title, start: seconds(startS) }))} />
        <NumberField label={t("playground.asset.length")} unit="s" step={0.1} min={TRACK_LIMITS.durationS.min} max={TRACK_LIMITS.durationS.max} value={Math.max(routeDuration(asset, placement, timelineS), TRACK_LIMITS.durationS.min)} onChange={(durationS) => durationS !== null && durationS > 0 && change({ durationS, autoTiming: false }, t("playground.timeline.said.length", { title, length: seconds(durationS) }))} />
        <CheckField label={t("playground.asset.toEnd")} checked={!automatic && placement.durationS === null} onChange={(toEnd) => change({ autoTiming: false, durationS: toEnd ? null : Math.max(timelineS - placement.startS, TRACK_LIMITS.durationS.min) }, t("playground.timeline.said.toEnd", { title }))} />
        <NumberField label={t("playground.offset")} unit="s" step={0.1} min={0} value={placement.offsetS} onChange={(offsetS) => offsetS !== null && change({ offsetS }, t("playground.said.offset"))} />
      </Bar>
      {placement.yawDeg !== 0 ? <Note className="text-[0.65rem]"><span data-yaw-note="">{t("playground.yawNote", { yaw: formatNumber(placement.yawDeg, 0, language) })}</span></Note> : null}
      {!mirrorAllowed ? <Note className="text-[0.65rem]"><span data-mirror-note="">{t("playground.mirrorOnlySide")}</span></Note> : null}
      <Bar>
        <Button grouped className={cn("flex-1")} icon="copy" onClick={duplicate}>{t("playground.duplicate")}</Button>
        <Button grouped className="flex-1" icon="trash-2" onClick={remove}>{t("playground.remove")}</Button>
      </Bar>
    </Column>
  );
}
