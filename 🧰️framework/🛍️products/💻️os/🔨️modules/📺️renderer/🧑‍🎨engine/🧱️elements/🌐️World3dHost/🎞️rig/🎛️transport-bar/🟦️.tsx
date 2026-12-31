/** 🎛️ The playback bar of a surface with clips or cameras: clip, play and pause, stop, frame steps, scrubbing, speed, loop and
 * the camera to look through. It wraps on narrow screens and keeps its presses away from picking.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | rig}.
 */
import { surfaceControlProps } from "../../../🛠️ShellHelpers/🎛️surface-controls/🟦️.ts";
import { useMemo, useSyncExternalStore } from "../../../⚛️react-port/🟦️.ts";
import { Button, SharedBorderRow, Select, SelectContent, SelectItem, SelectTrigger, SelectValue, Slider } from "@semio-tech/ui-react";
import { rigProblemMessage, type RigCamera, type RigClip } from "../🧬️lane/🟦️.ts";
import { RIG_FRAME_SECONDS, RIG_SPEEDS, type RigTransportStore } from "../⏯️transport/🟦️.ts";
import { rigLabels, rigNumberText, rigTimeText } from "../🌐️labels/🟦️.ts";

const FREE_VIEW = "free";
const TRIGGER = "h-medium w-auto max-w-[min(100%,12rem)] min-w-0";

/** 🕰️ The scrubber and its readout; the one part that follows the clock. */
function RigTimeline({ id, store, locale }: { readonly id: string; readonly store: RigTransportStore; readonly locale: string }) {
  const { time, duration, clip } = useSyncExternalStore(store.subscribe, store.get, store.get);
  const labels = rigLabels(locale);
  const endpoint = useMemo(() => duration > 0 ? [duration] : [], [duration]);
  return (
    <SharedBorderRow className="min-w-[min(100%,12rem)] flex-1 items-center">
      <Slider id={`${id}-time`} className="min-w-0 flex-1" aria-label={labels.time} showLabel={false} showValue={false} disabled={clip === null} min={0} max={duration || 1} step={RIG_FRAME_SECONDS} snapValues={endpoint} value={[time]} formatDisplayValue={(value) => `${rigNumberText(value, locale)} ${labels.seconds}`} onValueChange={(values) => store.send({ type: "seek", time: values[0] ?? 0 })} />
      <span data-slot="rig-time" data-shared-border-cell="" className="min-w-0 px-single tabular-nums [overflow-wrap:anywhere]">{rigTimeText(time, duration, locale)}</span>
    </SharedBorderRow>
  );
}

export function RigTransportBar({ id, store, clips, cameras, locale }: {
  readonly id: string;
  readonly store: RigTransportStore;
  readonly clips: readonly RigClip[];
  readonly cameras: readonly RigCamera[];
  readonly locale: string;
}) {
  const labels = rigLabels(locale);
  const clip = useSyncExternalStore(store.subscribe, () => store.get().clip, () => store.get().clip);
  const playing = useSyncExternalStore(store.subscribe, () => store.get().playing, () => store.get().playing);
  const speed = useSyncExternalStore(store.subscribe, () => store.get().speed, () => store.get().speed);
  const loop = useSyncExternalStore(store.subscribe, () => store.get().loop, () => store.get().loop);
  const camera = useSyncExternalStore(store.subscribe, () => store.get().camera, () => store.get().camera);
  const clipOptions = useMemo(() => {
    const ordinals = clips.map((_, at) => rigNumberText(at + 1, locale, 0));
    const names = clips.map((item, at) => item.name || `${labels.unnamedClip} ${ordinals[at]}`);
    const counts = new Map<string, number>();
    for (const name of names) counts.set(name, (counts.get(name) ?? 0) + 1);
    return clips.map((item, at) => {
      const name = names[at]!;
      const suffix = ` (${ordinals[at]})`;
      let label = name;
      if (counts.get(name)! > 1) {
        do { label += suffix; } while (counts.has(label));
      }
      return { item, label };
    });
  }, [clips, labels.unnamedClip, locale]);
  const faults = clipOptions.filter(({ item }) => item.disabled !== null);
  const cameraNames = new Map<string, number>();
  for (const item of cameras) {
    if (item.name) cameraNames.set(item.name, (cameraNames.get(item.name) ?? 0) + 1);
  }
  const cameraLabel = (item: RigCamera) => {
    const number = rigNumberText(item.node + 1, locale, 0);
    if (!item.name) return `${labels.unnamedCamera} ${number}`;
    return (cameraNames.get(item.name) ?? 0) > 1 ? `${item.name} (${number})` : item.name;
  };
  const held = clip === null;
  return (
    <SharedBorderRow orientation="vertical" className="pointer-events-auto z-30 mx-auto min-h-0 w-full max-w-3xl shrink-0 bg-background">
      <SharedBorderRow
        framed={false}
        wrap
        role="group"
        aria-label={labels.bar}
        data-slot="rig-transport"
        data-gesture-bar="bottom"
        className="min-h-0 cursor-default select-none overflow-y-auto overscroll-contain bg-background text-xs [overflow-wrap:anywhere] pointer-coarse:[&_button]:min-h-[44px] pointer-coarse:[&_button]:min-w-[44px]"
        {...surfaceControlProps}
        onContextMenu={(event) => { event.preventDefault(); event.stopPropagation(); }}
      >
        {clips.length > 0 ? (
          <>
            <Select id={`${id}-clip`} value={clip ?? undefined} onValueChange={(value) => { const next = clips.find((item) => item.id === value); if (next) store.send({ type: "select", clip: next }); }}>
              <SelectTrigger id={`${id}-clip`} aria-label={labels.clip} className={TRIGGER} size="sm"><SelectValue placeholder={labels.clip} /></SelectTrigger>
              <SelectContent>{clipOptions.map(({ item, label }) => <SelectItem key={item.id} value={item.id} disabled={item.disabled !== null}>{label}</SelectItem>)}</SelectContent>
            </Select>
            <Button type="button" variant="ghost" id={`${id}-back`} icon="skip-back" aria-label={labels.back} title={labels.back} disabled={held} onClick={() => store.send({ type: "step", frames: -1 })} />
            <Button type="button" variant="ghost" id={`${id}-play`} icon={playing ? "pause" : "play"} aria-label={playing ? labels.pause : labels.play} title={playing ? labels.pause : labels.play} aria-keyshortcuts="Space" disabled={held} onClick={() => store.send({ type: "toggle" })} />
            <Button type="button" variant="ghost" id={`${id}-forward`} icon="skip-forward" aria-label={labels.forward} title={labels.forward} disabled={held} onClick={() => store.send({ type: "step", frames: 1 })} />
            <Button type="button" variant="ghost" id={`${id}-stop`} icon="square" aria-label={labels.stop} title={labels.stop} disabled={held} onClick={() => store.send({ type: "stop" })} />
            <RigTimeline id={id} store={store} locale={locale} />
            <Select id={`${id}-speed`} value={String(speed)} onValueChange={(value) => store.send({ type: "speed", speed: Number(value) })}>
              <SelectTrigger id={`${id}-speed`} aria-label={labels.speed} className={TRIGGER} size="sm"><SelectValue /></SelectTrigger>
              <SelectContent>{RIG_SPEEDS.map((value) => <SelectItem key={value} value={String(value)}>{`${rigNumberText(value, locale, 0)}×`}</SelectItem>)}</SelectContent>
            </Select>
            <Button type="button" variant={loop ? "outline" : "ghost"} id={`${id}-loop`} icon="rotate-cw" aria-label={labels.loop} title={labels.loop} aria-pressed={loop} onClick={() => store.send({ type: "loop", loop: !loop })} />
          </>
        ) : null}
        {cameras.length > 0 ? (
          <Select id={`${id}-camera`} value={camera ?? FREE_VIEW} onValueChange={(value) => store.send({ type: "camera", camera: value === FREE_VIEW ? null : value })}>
            <SelectTrigger id={`${id}-camera`} aria-label={labels.camera} className={TRIGGER} size="sm"><SelectValue /></SelectTrigger>
            <SelectContent>
              <SelectItem value={FREE_VIEW}>{labels.freeView}</SelectItem>
              {cameras.map(item => <SelectItem key={item.id} value={item.id}>{cameraLabel(item)}</SelectItem>)}
            </SelectContent>
          </Select>
        ) : null}
        {camera !== null ? <Button type="button" variant="outline" id={`${id}-free`} icon="rotate-ccw" text={labels.freeView} onClick={() => store.send({ type: "camera", camera: null })} /> : null}
        {faults.length > 0 ? (
          <ul role="status" data-shared-border-cell="" data-slot="rig-faults" className="basis-full text-destructive-foreground">
            {faults.map(({ item, label }) => <li key={item.id}>{`${label}: ${rigProblemMessage(item.disabled!, locale)}`}</li>)}
          </ul>
        ) : null}
      </SharedBorderRow>
    </SharedBorderRow>
  );
}

