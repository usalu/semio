/** 🎨️ The one colour picker: model fields, any typed notation, the saturation and brightness area with its hue strip, harmonies, contrast and the screen eyedropper. */
import * as React from "react";
import { Popover, PopoverContent, PopoverTrigger } from "../🗨️Popover/🟦️.tsx";
import { Button } from "../🔘️Button/🟦️.tsx";
import { useLabel } from "../🏷️Label/🟦️.tsx";
import type { UiTranslationSchema } from "../📚️I18n/🟦️.tsx";
import { COLOUR_CHANNELS, formatColour, type ColourModel, type Rgb } from "@semio-tech/ui-contract/colour/spaces";
import { followPicker, openPicker, pickerAreaKey, pickerAreaPosition, pickerHex, pickerHueKey, pickerValues, setPickerArea, setPickerField, setPickerHuePosition, setPickerModel, setPickerRgb, setPickerText, PICKER_MODELS, type PickerSession } from "@semio-tech/ui-contract/colour/picker";
import { harmony, HARMONY_OFFSETS, type Harmony } from "@semio-tech/ui-contract/colour/harmony";
import { contrastRatio, contrastVerdicts, nearestLightness } from "@semio-tech/ui-contract/colour/contrast";
import { screenEyedropper } from "@semio-tech/ui-contract/colour/eyedropper";
import { RecentSwatches, Swatch, recordRecentColor } from "./🎨️swatches/🟦️.tsx";

const MODEL_KEY = "semio.color.model";
const PALETTE = ["#000000", "#404040", "#808080", "#c0c0c0", "#ffffff", "#ff0000", "#ff8000", "#ffff00", "#80ff00", "#00ff00", "#00ff80", "#00ffff", "#0080ff", "#0000ff", "#8000ff", "#ff00ff"];
const TOUCH = "min-h-[var(--size-medium)] pointer-coarse:min-h-11";
const EDGE = "border border-border forced-colors:border-[CanvasText] focus-visible:outline-2 focus-visible:outline-ring";

function storedModel(): ColourModel {
  try {
    const stored = globalThis.localStorage?.getItem(MODEL_KEY);
    return PICKER_MODELS.find(model => model === stored) ?? "rgb";
  } catch {
    return "rgb";
  }
}

const hexOf = (rgb: Rgb): string => `#${rgb.map(channel => Math.round(channel * 255).toString(16).padStart(2, "0")).join("")}`;
const rgbOf = (hex: string): Rgb => [1, 3, 5].map(at => parseInt(hex.slice(at, at + 2), 16) / 255) as unknown as Rgb;

export interface ColourPickerProps {
  readonly id: string;
  readonly value: string;
  readonly label?: string;
  readonly labelledBy?: string;
  readonly describedBy?: string;
  readonly disabled?: boolean;
  readonly className?: string;
  readonly sharedBorderCell?: boolean;
  readonly swatchOnly?: boolean;
  readonly onPreview?: (hex: string) => void;
  readonly onPick: (hex: string) => void;
}

export function ColourPicker({ id, value, label, labelledBy, describedBy, disabled = false, className, sharedBorderCell, swatchOnly = false, onPreview, onPick }: ColourPickerProps) {
  const [open, setOpen] = React.useState(false);
  const [session, setSession] = React.useState<PickerSession>(() => openPicker(value, storedModel()));
  const [draft, setDraft] = React.useState<string | null>(null);
  const [unreadable, setUnreadable] = React.useState(false);
  React.useEffect(() => setSession(current => followPicker(current, value)), [value]);
  const choose = (next: PickerSession, commit: boolean) => {
    setSession(next);
    setDraft(null);
    setUnreadable(false);
    if (commit) onPick(pickerHex(next));
    else onPreview?.(pickerHex(next));
  };
  const typed = () => {
    if (draft === null) return;
    const next = setPickerText(session, draft);
    if ("refusal" in next) setUnreadable(true);
    else choose(next, true);
  };
  const hex = pickerHex(session);
  const [hue, saturation, brightness] = session.fields.hsb as readonly [number, number, number];
  const text = {
    model: useLabel("ui.host.colourModel"),
    text: useLabel("ui.host.colourText"),
    area: useLabel("ui.host.colourArea"),
    hue: useLabel("ui.host.colourHue"),
    saturation: useLabel("ui.host.colourSaturation"),
    brightness: useLabel("ui.host.colourBrightness"),
    gamut: useLabel("ui.host.colourOutOfGamut"),
    unreadable: useLabel("ui.host.colourUnreadable"),
    alpha: useLabel("ui.host.colourAlphaDropped"),
    palette: useLabel("ui.host.colourPalette"),
    recent: useLabel("ui.host.recentColor"),
  };
  return (
    <Popover open={open} onOpenChange={next => { setOpen(next); if (!next) recordRecentColor(hex); }}>
      <PopoverTrigger asChild>
        <button type="button" id={id} disabled={disabled} aria-label={label ? `${label} ${hex}` : undefined} aria-labelledby={labelledBy} aria-describedby={describedBy} data-slot="colour-picker" data-shared-border-cell={sharedBorderCell ? "" : undefined} className={`flex min-w-0 items-center gap-1 px-1 ${TOUCH} ${EDGE} ${className ?? (swatchOnly ? "" : "w-full")}`}>
          <span aria-hidden="true" className="size-4 shrink-0 border border-border [forced-color-adjust:none]" style={{ backgroundColor: hex }} />
          {swatchOnly ? null : <span className="truncate font-mono text-sm">{hex}</span>}
        </button>
      </PopoverTrigger>
      <PopoverContent aria-label={label ?? text.area} className="flex w-64 max-w-[90vw] flex-col gap-1 p-2">
        <Area session={session} label={text.area} valueText={`${text.saturation} ${Math.round(saturation)} %, ${text.brightness} ${Math.round(brightness)} %`} onChange={choose} />
        <Strip session={session} label={text.hue} hue={hue} onChange={choose} />
        <div role="group" aria-label={text.palette} className="flex flex-wrap gap-1">{PALETTE.map(color => <Swatch key={color} color={color} label={text.palette} disabled={disabled} onPick={picked => choose(setPickerRgb(session, rgbOf(picked)), true)} />)}</div>
        <RecentSwatches label={text.recent} disabled={disabled} onPick={picked => choose(setPickerRgb(session, rgbOf(picked)), true)} />
        <label className="flex items-center gap-1 text-sm">{text.model}
          <select className={`flex-1 bg-background ${TOUCH} ${EDGE}`} value={session.model} onChange={event => { const model = event.target.value as ColourModel; try { globalThis.localStorage?.setItem(MODEL_KEY, model); } catch { } setSession(setPickerModel(session, model)); setDraft(null); }}>
            {PICKER_MODELS.map(model => <option key={model} value={model}>{model.toUpperCase()}</option>)}
          </select>
        </label>
        <Fields session={session} onChange={next => choose(next, true)} />
        <label className="flex items-center gap-1 text-sm">{text.text}
          <input className={`min-w-0 flex-1 bg-background font-mono ${TOUCH} ${EDGE}`} spellCheck={false} aria-invalid={unreadable || undefined}
            value={draft ?? formatColour(session.model, pickerValues(session), 1)}
            onChange={event => { setDraft(event.target.value); setUnreadable(false); }}
            onKeyDown={event => { if (event.key !== "Enter") return; event.preventDefault(); typed(); }}
            onBlur={typed} />
        </label>
        {unreadable ? <span role="alert" className="text-destructive text-xs">{text.unreadable}</span> : null}
        {session.alphaDropped === null ? null : <span role="status" className="text-xs">⚠ {text.alpha} (α {Math.round(session.alphaDropped * 100)} %)</span>}
        {session.inGamut ? null : <span role="status" className="text-xs">⚠ {text.gamut}</span>}
        <ScreenPick onPicked={picked => choose(setPickerRgb(session, rgbOf(picked)), true)} />
        <Harmonies rgb={session.rgb} onPick={rgb => choose(setPickerRgb(session, rgb), true)} />
        <Contrast id={`${id}-against`} rgb={session.rgb} onPick={rgb => choose(setPickerRgb(session, rgb), true)} />
      </PopoverContent>
    </Popover>
  );
}

function fractions(event: React.PointerEvent<HTMLElement>): [number, number] {
  const box = event.currentTarget.getBoundingClientRect();
  return [(event.clientX - box.left) / box.width, (event.clientY - box.top) / box.height];
}

function drag(apply: (x: number, y: number, commit: boolean) => void) {
  return {
    onPointerDown: (event: React.PointerEvent<HTMLElement>) => { event.currentTarget.setPointerCapture(event.pointerId); event.currentTarget.focus(); apply(...fractions(event), false); },
    onPointerMove: (event: React.PointerEvent<HTMLElement>) => { if (event.currentTarget.hasPointerCapture(event.pointerId)) apply(...fractions(event), false); },
    onPointerUp: (event: React.PointerEvent<HTMLElement>) => apply(...fractions(event), true),
  };
}

function Area({ session, label, valueText, onChange }: { readonly session: PickerSession; readonly label: string; readonly valueText: string; readonly onChange: (next: PickerSession, commit: boolean) => void }) {
  const [x, y] = pickerAreaPosition(session);
  return (
    <div role="slider" tabIndex={0} aria-label={label} aria-valuemin={0} aria-valuemax={100} aria-valuenow={Math.round(x * 100)} aria-valuetext={valueText}
      className={`relative h-36 w-full touch-none [forced-color-adjust:none] ${EDGE}`}
      style={{ background: `linear-gradient(to top, #000, transparent), linear-gradient(to right, #fff, hsl(${session.fields.hsb[0]} 100% 50%))` }}
      onKeyDown={(event: React.KeyboardEvent) => { const next = pickerAreaKey(session, event.key, event.shiftKey); if (!next) return; event.preventDefault(); event.stopPropagation(); onChange(next, true); }}
      {...drag((left, top, commit) => onChange(setPickerArea(session, left, top), commit))}>
      <span aria-hidden="true" className="pointer-events-none absolute size-3 -translate-x-1/2 -translate-y-1/2 border-2 border-white outline outline-1 outline-black" style={{ left: `${x * 100}%`, top: `${y * 100}%` }} />
    </div>
  );
}

function Strip({ session, label, hue, onChange }: { readonly session: PickerSession; readonly label: string; readonly hue: number; readonly onChange: (next: PickerSession, commit: boolean) => void }) {
  return (
    <div role="slider" tabIndex={0} aria-label={label} aria-valuemin={0} aria-valuemax={359} aria-valuenow={Math.round(hue)}
      className={`relative h-5 w-full touch-none pointer-coarse:h-11 [forced-color-adjust:none] ${EDGE}`}
      style={{ background: "linear-gradient(to right, #f00, #ff0, #0f0, #0ff, #00f, #f0f, #f00)" }}
      onKeyDown={(event: React.KeyboardEvent) => { const next = pickerHueKey(session, event.key, event.shiftKey); if (!next) return; event.preventDefault(); event.stopPropagation(); onChange(next, true); }}
      {...drag((left, _, commit) => onChange(setPickerHuePosition(session, left), commit))}>
      <span aria-hidden="true" className="pointer-events-none absolute inset-y-0 w-1 -translate-x-1/2 border border-black bg-white" style={{ left: `${(hue / 359) * 100}%` }} />
    </div>
  );
}

type ChannelKey = keyof UiTranslationSchema["ui"]["host"];
const CHANNEL_KEYS: Readonly<Record<ColourModel, readonly ChannelKey[]>> = {
  rgb: ["colourRed", "colourGreen", "colourBlue"],
  hsl: ["colourHue", "colourSaturation", "colourLightness"],
  hsb: ["colourHue", "colourSaturation", "colourBrightness"],
  hwb: ["colourHue", "colourWhiteness", "colourBlackness"],
  cmyk: ["colourCyan", "colourMagenta", "colourYellow", "colourKey"],
  lab: ["colourLightness", "colourLabA", "colourLabB"],
  oklch: ["colourLightness", "colourChroma", "colourHue"],
};

function Fields({ session, onChange }: { readonly session: PickerSession; readonly onChange: (next: PickerSession) => void }) {
  return <div className="flex gap-1">{COLOUR_CHANNELS[session.model].map((field, index) => <Field key={`${session.model}.${field.id}`} name={CHANNEL_KEYS[session.model][index]!} value={pickerValues(session)[index]!} field={field} onCommit={value => onChange(setPickerField(session, index, value))} />)}</div>;
}

function Field({ name, value, field, onCommit }: { readonly name: ChannelKey; readonly value: number; readonly field: { readonly minimum: number; readonly maximum: number; readonly step: number; readonly decimals: number }; readonly onCommit: (value: number) => void }) {
  const label = useLabel(`ui.host.${name}`);
  const [draft, setDraft] = React.useState<string | null>(null);
  const commit = () => { if (draft === null) return; const next = Number(draft); setDraft(null); if (draft.trim() !== "" && Number.isFinite(next)) onCommit(next); };
  return (
    <label className="flex min-w-0 flex-1 flex-col text-xs">{label}
      <input type="number" className={`w-full min-w-0 bg-background ${TOUCH} ${EDGE}`} min={field.minimum} max={field.maximum} step={field.step}
        value={draft ?? String(Number(value.toFixed(field.decimals)))} onChange={event => setDraft(event.target.value)} onBlur={commit}
        onKeyDown={event => { if (event.key === "Enter") { event.preventDefault(); commit(); } }} />
    </label>
  );
}

function ScreenPick({ onPicked }: { readonly onPicked: (hex: string) => void }) {
  const [dropper] = React.useState(() => screenEyedropper());
  const pickLabel = useLabel("ui.host.screenEyedropper");
  const refusedLabel = useLabel("ui.host.screenEyedropperRefused");
  const [refused, setRefused] = React.useState(false);
  const abort = React.useRef<AbortController | null>(null);
  React.useEffect(() => () => abort.current?.abort(), []);
  if (!dropper) return null;
  return <>
    <Button icon={{ kind: "emoji", emoji: "💧" }} text={pickLabel} className={TOUCH} onClick={() => {
      abort.current?.abort();
      abort.current = new AbortController();
      setRefused(false);
      void dropper.pick(abort.current.signal).then(result => {
        if (result.status === "picked") onPicked(result.value);
        else setRefused(result.status === "refused");
      });
    }} />
    <span role="status" className="text-xs">{refused ? refusedLabel : ""}</span>
  </>;
}

function Harmonies({ rgb, onPick }: { readonly rgb: Rgb; readonly onPick: (rgb: Rgb) => void }) {
  const title = useLabel("ui.host.colourHarmony");
  const outside = useLabel("ui.host.colourOutOfGamut");
  const names: Readonly<Record<Harmony, string>> = {
    complementary: useLabel("ui.host.harmonyComplementary"),
    analogous: useLabel("ui.host.harmonyAnalogous"),
    triadic: useLabel("ui.host.harmonyTriadic"),
    splitComplementary: useLabel("ui.host.harmonySplit"),
    tetradic: useLabel("ui.host.harmonyTetradic"),
    monochromatic: useLabel("ui.host.harmonyMonochromatic"),
  };
  return (
    <details>
      <summary className={TOUCH}>{title}</summary>
      {(Object.keys(HARMONY_OFFSETS) as Harmony[]).map(kind => (
        <div key={kind} role="group" aria-label={names[kind]} className="flex flex-wrap items-center gap-1 text-xs">
          <span className="w-full">{names[kind]}</span>
          {harmony(kind, "oklch", rgb).map((colour, index) => <Swatch key={index} color={hexOf(colour.rgb)} label={colour.inGamut ? names[kind] : `${names[kind]}, ${outside}`} disabled={false} onPick={() => onPick(colour.rgb)} />)}
        </div>
      ))}
    </details>
  );
}

function Contrast({ id, rgb, onPick }: { readonly id: string; readonly rgb: Rgb; readonly onPick: (rgb: Rgb) => void }) {
  const [against, setAgainst] = React.useState("#ffffff");
  const title = useLabel("ui.host.colourContrast");
  const againstLabel = useLabel("ui.host.contrastAgainst");
  const ratioLabel = useLabel("ui.host.contrastRatio");
  const pass = useLabel("ui.host.contrastPass");
  const fail = useLabel("ui.host.contrastFail");
  const fixLabel = useLabel("ui.host.contrastFix");
  const noFix = useLabel("ui.host.contrastNoFix");
  const rows = [
    [useLabel("ui.host.contrastAaNormal"), "aaNormal"],
    [useLabel("ui.host.contrastAaLarge"), "aaLarge"],
    [useLabel("ui.host.contrastAaGraphics"), "aaGraphics"],
    [useLabel("ui.host.contrastAaaNormal"), "aaaNormal"],
    [useLabel("ui.host.contrastAaaLarge"), "aaaLarge"],
  ] as const;
  const background = rgbOf(against);
  const ratio = contrastRatio([rgb[0], rgb[1], rgb[2], 1], background);
  const verdicts = contrastVerdicts(ratio);
  const fix = nearestLightness([rgb[0], rgb[1], rgb[2], 1], background, 4.5);
  return (
    <details>
      <summary className={TOUCH}>{title}</summary>
      <span className="flex items-center gap-1 text-xs">{againstLabel} <ColourPicker id={id} value={against} label={againstLabel} onPreview={setAgainst} onPick={setAgainst} /></span>
      <p role="status" className="text-xs">{ratioLabel} {ratio.toFixed(2)} : 1</p>
      <ul className="text-xs">{rows.map(([name, key]) => <li key={key}>{name}: <strong>{verdicts[key] ? pass : fail}</strong></li>)}</ul>
      {verdicts.aaNormal ? null : fix ? <Button icon={{ kind: "text", text: "◐" }} text={fixLabel} className={TOUCH} onClick={() => onPick(fix.rgb)} /> : <p className="text-xs">{noFix}</p>}
    </details>
  );
}
