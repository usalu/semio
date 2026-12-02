/** ⏯️ Transport: the playback clock of a timeline and its controls — play and pause, step to the previous or next contact, scrub, speed, replay.
 *
 * The clock is ephemeral local state: it lives in a ref and is published at most once per animation frame, pauses while the page is hidden and honours reduced motion by never auto-playing. Every control is a real button or range with a visible name and at least 44 px on a touch device.
 *
 * @see ../../🔌️library/🎞️timeline/🟦️.ts — the contact times
 */
import { useCallback, useEffect, useRef, useState, type ReactElement } from "react";
import { SPEEDS, type Speed } from "../../💾️persistence/🟦️.ts";
import { Bar, Button, Segmented, SliderField } from "../../🪟️chrome/🟦️.tsx";
import { useSite } from "../../🧭️context/🟦️.tsx";

/** ⏱️ What the clock publishes. */
export type Clock = { readonly timeS: number; readonly playing: boolean };

/** 🪝️ The playback clock of a timeline of `durationS` seconds at `speed`. `autoplay` starts it when the timeline changes; it stops at the end unless `loop`. */
export function usePlayback(durationS: number, speed: number, options: { readonly autoplay: boolean; readonly loop?: boolean; readonly resetKey: string; readonly startS?: number }): { readonly clock: Clock; readonly play: () => void; readonly pause: () => void; readonly toggle: () => void; readonly seek: (timeS: number) => void; readonly replay: () => void } {
  const startS = options.startS ?? 0;
  const [clock, setClock] = useState<Clock>({ timeS: startS, playing: options.autoplay });
  const startRef = useRef(startS);
  startRef.current = startS;
  const state = useRef(clock);
  const speedRef = useRef(speed);
  speedRef.current = speed;
  const duration = useRef(durationS);
  duration.current = durationS;
  const loop = options.loop === true;
  const publish = useCallback((next: Clock): void => {
    state.current = next;
    setClock(next);
  }, []);
  useEffect(() => {
    publish({ timeS: startRef.current, playing: options.autoplay });
  }, [options.resetKey, options.autoplay, publish]);
  useEffect(() => {
    if (!clock.playing) return;
    let frame = 0;
    let last = performance.now();
    const tick = (now: number): void => {
      const dt = Math.min((now - last) / 1000, 0.1);
      last = now;
      if (!document.hidden) {
        let timeS = state.current.timeS + dt * speedRef.current;
        let playing = true;
        if (timeS >= duration.current) {
          if (loop) timeS = startRef.current + ((timeS - startRef.current) % Math.max(duration.current - startRef.current, 1e-3));
          else {
            timeS = duration.current;
            playing = false;
          }
        }
        publish({ timeS, playing });
        if (!playing) return;
      }
      frame = requestAnimationFrame(tick);
    };
    frame = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(frame);
  }, [clock.playing, loop, publish]);
  return {
    clock,
    play: () => publish({ timeS: state.current.timeS >= duration.current ? startRef.current : state.current.timeS, playing: true }),
    pause: () => publish({ ...state.current, playing: false }),
    toggle: () => publish(state.current.playing ? { ...state.current, playing: false } : { timeS: state.current.timeS >= duration.current ? startRef.current : state.current.timeS, playing: true }),
    seek: (timeS) => publish({ timeS: Math.min(Math.max(timeS, startRef.current), duration.current), playing: false }),
    replay: () => publish({ timeS: startRef.current, playing: true }),
  };
}

/** ⏯️ The transport bar. `contacts` are the times the step buttons jump between. */
export function Transport(props: {
  readonly clock: Clock;
  readonly durationS: number;
  readonly startS?: number;
  readonly contacts: readonly number[];
  readonly speed: Speed;
  readonly onToggle: () => void;
  readonly onSeek: (timeS: number) => void;
  readonly onReplay: () => void;
  readonly onSpeed: (speed: Speed) => void;
  readonly compact?: boolean;
  readonly bar?: boolean;
}): ReactElement {
  const { t } = useSite();
  const { clock, durationS, contacts } = props;
  const next = contacts.find((time) => time > clock.timeS + 0.02);
  const previous = [...contacts].reverse().find((time) => time < clock.timeS - 0.02);
  const clockText = `${(clock.timeS - (props.startS ?? 0)).toFixed(1)} / ${(durationS - (props.startS ?? 0)).toFixed(1)} s`;
  const buttons = (
    <>
      <Button grouped icon="skip-back" aria-label={t("transport.previous")} title={t("transport.previous")} disabled={previous === undefined && clock.timeS <= (props.startS ?? 0) + 0.02} onClick={() => props.onSeek(previous ?? props.startS ?? 0)} />
      <Button grouped variant="primary" icon={clock.playing ? "pause" : "play"} aria-label={clock.playing ? t("transport.pause") : t("transport.play")} aria-keyshortcuts="Space" className={props.bar ? "" : "min-w-24 flex-1"} onClick={props.onToggle}>{props.compact ? null : clock.playing ? t("transport.pause") : t("transport.play")}</Button>
      <Button grouped icon="skip-forward" aria-label={t("transport.next")} title={t("transport.next")} disabled={next === undefined} onClick={() => next !== undefined && props.onSeek(next)} />
      <Button grouped icon="rotate-ccw" aria-label={t("transport.replay")} title={t("transport.replay")} aria-keyshortcuts="R" onClick={props.onReplay}>{props.compact ? null : t("transport.replay")}</Button>
    </>
  );
  const speeds = <Segmented hideLabel label={t("transport.speed")} value={props.speed} onChange={props.onSpeed} options={SPEEDS.map((value) => ({ value, label: `${value}×`, title: t("transport.speedValue", { speed: value }), name: t("transport.speedValue", { speed: value }) }))} className={props.bar ? "" : "w-full"} />;
  if (props.bar)
    return (
      <div role="group" aria-label={t("transport.label")} data-volleyball-transport="" className="flex w-full items-stretch bg-background/95">
        <Bar below="never">{buttons}</Bar>
        <SliderField label={t("transport.scrub")} value={clock.timeS} min={props.startS ?? 0} max={Math.max(durationS, 0.1)} step={0.01} onChange={props.onSeek} text={clockText} className="min-w-0 flex-1" />
        {speeds}
      </div>
    );
  return (
    <div role="group" aria-label={t("transport.label")} data-volleyball-transport="" className="flex flex-col">
      <SliderField label={t("transport.scrub")} value={clock.timeS} min={props.startS ?? 0} max={Math.max(durationS, 0.1)} step={0.01} onChange={props.onSeek} text={clockText} />
      <Bar below="never" className="w-full">{buttons}</Bar>
      {speeds}
    </div>
  );
}
