# 🎨️ Plan: colour interface (phase B)

`D`, `S`, `E` as in the session brief. `C` = `🧰️framework/🔨️modules/🖱️ui/🧬️contract/🎨️colour`. `W` = `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu`. `R` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements`. Schema batches 3 and 4: `🎨️plan-swatch-schema.md`.

> **Phase B:** `🧾️edits/colour-interface.json` is authoritative for sections 0 to 4. One change against section 3.2 to 3.4: the colour vision travels in the layers' meta record (`colourVision: {mode, unavailable}`), not in new `Canvas2dScene` fields, so no scene literal changes; the web filter is `📐️Canvas2dHost/👁️colour-vision/🟦️.tsx`.

## Failures, unverified, open decisions

- **Nothing was applied, compiled or type-checked.** No Rust of the new modules is compiled. Their TypeScript tests ran under Node with a `bun:test` stand-in (hand check, all passed: picker 2, eyedropper 3, stroke paint 1, pattern transform 2, thumbnail 3). The Rust test files were never run.
- The wgpu code (§2) and the tint edits (§3.4) were written against the code as read, not compiled. Weakest points: `return` inside the accessibility `Value` arm, paint budget of one colour row, and whether `mark_dirty` on the owner resyncs the cells during a drag.
- Still rules, not code: the image-publication branch (§4.5) and the panel rows (§5).
- wgpu: a popup with both sections open needs 2 columns and 18 rows; a viewport lower than about 18 control heights clips it.
- wgpu: a swatch picks and closes the popup (as today); the web popup stays open.
- The vision measure cannot be disabled (`WindowMeasure::Select` has no such field, paint has no path to the guest); a refusal is shown as text in the canvas.
- The wgpu picker session is a thread-local of the layout crate (one popup is open at a time).
- Confirmed by the coordinator: owned web popup, stored `#rrggbb`, asset-only pattern import, whole-library swatch diff, tint matrix on compositing scopes.
- Decision: the wgpu hosts always show the "not available" text for the eyedropper, also when the wgpu target runs in a browser.
- Unverified: `UiNode::Image` thumbnails with a retained source render on both hosts inside a tree item.

## Name conflicts with other plans

| Place | Other plan | Rule |
| --- | --- | --- |
| Stroke inspector | `🧵️plan-outlines.md` §width profile: section `drawing-inspector.width-profile` "after the `strokeDashOffset` row" | It is a section of its own. This plan adds `drawing-inspector.stroke` (paint) and `drawing-inspector.stroke.stops` after the fill stops. Order: fill, fill stops, stroke paint, stroke stops, then width profile. |
| `StrokeStyle` | `🧵️plan-width-profile.md` | `edit_stroke_paint` clones the stroke, so `width_profile` survives. No new constructor here. |
| `DrawingCanvasWindowConfig` | view-features work (outline view, pixel grid, rotation) | All append fields to the same eight places. Re-read; append `vision` after whatever is last. |
| `render_with_preview` | `🧵️plan-tools.md`, `🧵️plan-regions.md` | They add sections further down; anchors here are the fill block only. |
| Eyedropper | existing draw eyedropper tool (if any) | All ids here start with `screenEyedropper`. |

## 0. Mounting the new modules

| Module | Edit |
| --- | --- |
| `C/🎛️picker` | in `C/🦀️.rs` after `pub mod vision;` add `#[path = "🎛️picker/🦀️.rs"]` + `pub mod picker;`; `package.json` of the contract: `"./colour/picker": "./🎨️colour/🎛️picker/🟦️.ts",` |
| `C/💧️eyedropper` (web only) | `"./colour/eyedropper": "./🎨️colour/💧️eyedropper/🟦️.ts",` |
| `S/🧬️schema/🎨️fill/{🖌️stroke-paint,🧭️pattern-transform}` | in `🎨️fill/🦀️.rs` after `pub mod swatches;`: `#[path="🖌️stroke-paint/🦀️.rs"]\npub mod stroke_paint;` and `#[path="🧭️pattern-transform/🦀️.rs"]\npub mod pattern_transform;` |
| `S/🧬️schema/🖼️image/🔎️thumbnail` | beside the `image_crop` mount in `S/🧬️schema/🦀️.rs`: `#[path="🖼️image/🔎️thumbnail/🦀️.rs"]\npub mod thumbnail;` |
| Cargo | `semio-ui-contract-colour` for `W/🧱️layout-stack` (§2) and for the canvas2d wgpu renderer crate under `R/🎞️Scenes` (§3.4). Lock: `repo dependencies lock`. |

## 1. Web picker (features 1, 2, 3)

### 1.1 Labels — `🧰️framework/🔨️modules/🖱️ui/🌐️i18n/🧩️content-hosts/🟦️.ts` and `🧱️elements/📚️I18n/🟦️.tsx`

In `contentHostsDe.host` and `contentHostsEn.host`, directly after the `recentColor` line of each (two different lines: `"Recent colour"` is the English one).

German:
````ts
    colourAlphaDropped: { label: { normal: "Die eingegebene Deckkraft wurde nicht übernommen. Stelle sie im Feld „Deckkraft“ ein.", beginner: "Die eingegebene Deckkraft wurde nicht übernommen. Stelle sie im Feld „Deckkraft“ ein." } },
    colourModel: { label: { normal: "Modell", beginner: "Modell" } },
    colourText: { label: { normal: "Farbwert", beginner: "Farbwert" } },
    colourArea: { label: { normal: "Sättigung und Helligkeit", beginner: "Sättigung und Helligkeit" } },
    colourHue: { label: { normal: "Farbton", beginner: "Farbton" } },
    colourSaturation: { label: { normal: "Sättigung", beginner: "Sättigung" } },
    colourLightness: { label: { normal: "Helligkeit (L)", beginner: "Helligkeit (L)" } },
    colourBrightness: { label: { normal: "Helligkeit", beginner: "Helligkeit" } },
    colourWhiteness: { label: { normal: "Weißanteil", beginner: "Weißanteil" } },
    colourBlackness: { label: { normal: "Schwarzanteil", beginner: "Schwarzanteil" } },
    colourCyan: { label: { normal: "Cyan", beginner: "Cyan" } },
    colourMagenta: { label: { normal: "Magenta", beginner: "Magenta" } },
    colourYellow: { label: { normal: "Gelb", beginner: "Gelb" } },
    colourKey: { label: { normal: "Schwarz", beginner: "Schwarz" } },
    colourRed: { label: { normal: "Rot", beginner: "Rot" } },
    colourGreen: { label: { normal: "Grün", beginner: "Grün" } },
    colourBlue: { label: { normal: "Blau", beginner: "Blau" } },
    colourLabA: { label: { normal: "a (Grün bis Rot)", beginner: "a (Grün bis Rot)" } },
    colourLabB: { label: { normal: "b (Blau bis Gelb)", beginner: "b (Blau bis Gelb)" } },
    colourChroma: { label: { normal: "Buntheit", beginner: "Buntheit" } },
    colourOutOfGamut: { label: { normal: "Außerhalb von sRGB; die nächste Farbe wird verwendet.", beginner: "Außerhalb von sRGB; die nächste Farbe wird verwendet." } },
    colourUnreadable: { label: { normal: "Das ist keine Farbe.", beginner: "Das ist keine Farbe." } },
    colourPalette: { label: { normal: "Palette", beginner: "Palette" } },
    screenEyedropper: { label: { normal: "Vom Bildschirm aufnehmen", beginner: "Vom Bildschirm aufnehmen" } },
    screenEyedropperRefused: { label: { normal: "Der Browser hat das Aufnehmen vom Bildschirm nicht erlaubt.", beginner: "Der Browser hat das Aufnehmen vom Bildschirm nicht erlaubt." } },
    screenEyedropperUnavailable: { label: { normal: "Aufnehmen vom Bildschirm ist in dieser App nicht verfügbar.", beginner: "Aufnehmen vom Bildschirm ist in dieser App nicht verfügbar." } },
    colourHarmony: { label: { normal: "Farbharmonien", beginner: "Farbharmonien" } },
    harmonyComplementary: { label: { normal: "Komplementär", beginner: "Komplementär" } },
    harmonyAnalogous: { label: { normal: "Analog", beginner: "Analog" } },
    harmonyTriadic: { label: { normal: "Triadisch", beginner: "Triadisch" } },
    harmonySplit: { label: { normal: "Geteilt komplementär", beginner: "Geteilt komplementär" } },
    harmonyTetradic: { label: { normal: "Tetradisch", beginner: "Tetradisch" } },
    harmonyMonochromatic: { label: { normal: "Monochrom", beginner: "Monochrom" } },
    colourContrast: { label: { normal: "Kontrastprüfung", beginner: "Kontrastprüfung" } },
    contrastAgainst: { label: { normal: "Gegen", beginner: "Gegen" } },
    contrastRatio: { label: { normal: "Kontrastverhältnis", beginner: "Kontrastverhältnis" } },
    contrastAaNormal: { label: { normal: "AA, normaler Text", beginner: "AA, normaler Text" } },
    contrastAaLarge: { label: { normal: "AA, großer Text", beginner: "AA, großer Text" } },
    contrastAaGraphics: { label: { normal: "AA, Grafiken", beginner: "AA, Grafiken" } },
    contrastAaaNormal: { label: { normal: "AAA, normaler Text", beginner: "AAA, normaler Text" } },
    contrastAaaLarge: { label: { normal: "AAA, großer Text", beginner: "AAA, großer Text" } },
    contrastPass: { label: { normal: "bestanden", beginner: "bestanden" } },
    contrastFail: { label: { normal: "nicht bestanden", beginner: "nicht bestanden" } },
    contrastFix: { label: { normal: "Nächste bestehende Farbe verwenden", beginner: "Nächste bestehende Farbe verwenden" } },
    contrastNoFix: { label: { normal: "Keine Helligkeit dieses Farbtons besteht.", beginner: "Keine Helligkeit dieses Farbtons besteht." } },
````
English:
````ts
    colourAlphaDropped: { label: { normal: "The typed opacity was not applied. Set it in the Opacity field.", beginner: "The typed opacity was not applied. Set it in the Opacity field." } },
    colourModel: { label: { normal: "Model", beginner: "Model" } },
    colourText: { label: { normal: "Colour value", beginner: "Colour value" } },
    colourArea: { label: { normal: "Saturation and brightness", beginner: "Saturation and brightness" } },
    colourHue: { label: { normal: "Hue", beginner: "Hue" } },
    colourSaturation: { label: { normal: "Saturation", beginner: "Saturation" } },
    colourLightness: { label: { normal: "Lightness", beginner: "Lightness" } },
    colourBrightness: { label: { normal: "Brightness", beginner: "Brightness" } },
    colourWhiteness: { label: { normal: "Whiteness", beginner: "Whiteness" } },
    colourBlackness: { label: { normal: "Blackness", beginner: "Blackness" } },
    colourCyan: { label: { normal: "Cyan", beginner: "Cyan" } },
    colourMagenta: { label: { normal: "Magenta", beginner: "Magenta" } },
    colourYellow: { label: { normal: "Yellow", beginner: "Yellow" } },
    colourKey: { label: { normal: "Black", beginner: "Black" } },
    colourRed: { label: { normal: "Red", beginner: "Red" } },
    colourGreen: { label: { normal: "Green", beginner: "Green" } },
    colourBlue: { label: { normal: "Blue", beginner: "Blue" } },
    colourLabA: { label: { normal: "a (green to red)", beginner: "a (green to red)" } },
    colourLabB: { label: { normal: "b (blue to yellow)", beginner: "b (blue to yellow)" } },
    colourChroma: { label: { normal: "Chroma", beginner: "Chroma" } },
    colourOutOfGamut: { label: { normal: "Outside sRGB; the nearest colour is used.", beginner: "Outside sRGB; the nearest colour is used." } },
    colourUnreadable: { label: { normal: "This is not a colour.", beginner: "This is not a colour." } },
    colourPalette: { label: { normal: "Palette", beginner: "Palette" } },
    screenEyedropper: { label: { normal: "Pick from screen", beginner: "Pick from screen" } },
    screenEyedropperRefused: { label: { normal: "The browser did not allow picking from the screen.", beginner: "The browser did not allow picking from the screen." } },
    screenEyedropperUnavailable: { label: { normal: "Picking from the screen is not available in this app.", beginner: "Picking from the screen is not available in this app." } },
    colourHarmony: { label: { normal: "Harmonies", beginner: "Harmonies" } },
    harmonyComplementary: { label: { normal: "Complementary", beginner: "Complementary" } },
    harmonyAnalogous: { label: { normal: "Analogous", beginner: "Analogous" } },
    harmonyTriadic: { label: { normal: "Triadic", beginner: "Triadic" } },
    harmonySplit: { label: { normal: "Split complementary", beginner: "Split complementary" } },
    harmonyTetradic: { label: { normal: "Tetradic", beginner: "Tetradic" } },
    harmonyMonochromatic: { label: { normal: "Monochromatic", beginner: "Monochromatic" } },
    colourContrast: { label: { normal: "Contrast check", beginner: "Contrast check" } },
    contrastAgainst: { label: { normal: "Against", beginner: "Against" } },
    contrastRatio: { label: { normal: "Contrast ratio", beginner: "Contrast ratio" } },
    contrastAaNormal: { label: { normal: "AA, normal text", beginner: "AA, normal text" } },
    contrastAaLarge: { label: { normal: "AA, large text", beginner: "AA, large text" } },
    contrastAaGraphics: { label: { normal: "AA, graphics", beginner: "AA, graphics" } },
    contrastAaaNormal: { label: { normal: "AAA, normal text", beginner: "AAA, normal text" } },
    contrastAaaLarge: { label: { normal: "AAA, large text", beginner: "AAA, large text" } },
    contrastPass: { label: { normal: "passes", beginner: "passes" } },
    contrastFail: { label: { normal: "fails", beginner: "fails" } },
    contrastFix: { label: { normal: "Use the nearest passing colour", beginner: "Use the nearest passing colour" } },
    contrastNoFix: { label: { normal: "No lightness of this hue passes.", beginner: "No lightness of this hue passes." } },
````
Type, after `readonly recentColor: UiLabelValue;` in `📚️I18n/🟦️.tsx`:
````ts
      readonly colourAlphaDropped: UiLabelValue;
      readonly colourModel: UiLabelValue;
      readonly colourText: UiLabelValue;
      readonly colourArea: UiLabelValue;
      readonly colourHue: UiLabelValue;
      readonly colourSaturation: UiLabelValue;
      readonly colourLightness: UiLabelValue;
      readonly colourBrightness: UiLabelValue;
      readonly colourWhiteness: UiLabelValue;
      readonly colourBlackness: UiLabelValue;
      readonly colourCyan: UiLabelValue;
      readonly colourMagenta: UiLabelValue;
      readonly colourYellow: UiLabelValue;
      readonly colourKey: UiLabelValue;
      readonly colourRed: UiLabelValue;
      readonly colourGreen: UiLabelValue;
      readonly colourBlue: UiLabelValue;
      readonly colourLabA: UiLabelValue;
      readonly colourLabB: UiLabelValue;
      readonly colourChroma: UiLabelValue;
      readonly colourOutOfGamut: UiLabelValue;
      readonly colourUnreadable: UiLabelValue;
      readonly colourPalette: UiLabelValue;
      readonly screenEyedropper: UiLabelValue;
      readonly screenEyedropperRefused: UiLabelValue;
      readonly screenEyedropperUnavailable: UiLabelValue;
      readonly colourHarmony: UiLabelValue;
      readonly harmonyComplementary: UiLabelValue;
      readonly harmonyAnalogous: UiLabelValue;
      readonly harmonyTriadic: UiLabelValue;
      readonly harmonySplit: UiLabelValue;
      readonly harmonyTetradic: UiLabelValue;
      readonly harmonyMonochromatic: UiLabelValue;
      readonly colourContrast: UiLabelValue;
      readonly contrastAgainst: UiLabelValue;
      readonly contrastRatio: UiLabelValue;
      readonly contrastAaNormal: UiLabelValue;
      readonly contrastAaLarge: UiLabelValue;
      readonly contrastAaGraphics: UiLabelValue;
      readonly contrastAaaNormal: UiLabelValue;
      readonly contrastAaaLarge: UiLabelValue;
      readonly contrastPass: UiLabelValue;
      readonly contrastFail: UiLabelValue;
      readonly contrastFix: UiLabelValue;
      readonly contrastNoFix: UiLabelValue;
````

Add the same keys to the translation-totality fixture if its test enumerates `ui.host.*`.

### 1.2 Memory of the model

In the new component (`semio.color.model`, `localStorage`), beside `semio.color.recent`.

### 1.3 New shared element `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🎨️ColourPicker/🟦️.tsx`

It lives in the UI element layer, so the tree control, the shell and the interpreter all use it: there is no hard reason to keep a native input anywhere. Move `R/🗣️Interpreter/🎨️swatches` (with its `🧪️tests`) to `🧱️elements/🎨️ColourPicker/🎨️swatches`; in it replace `from "../../⚛️react-port/🟦️.ts"` by `from "react"`. The path in `🧰️framework/🔨️modules/🖱️ui/🧪️tests/📅️picker-models/🦀️.rs` (`include_str!` of the swatch fixture) moves with it.

Exports: `🧰️framework/🔨️modules/🖱️ui/package.json` gains `"./elements/ColourPicker": "./🧱️elements/🎨️ColourPicker/🟦️.tsx",`; `🎯️targets/⚛️react/📚️component-exports/🟦️.ts` gains `export { ColourPicker, type ColourPickerProps } from "@semio-tech/ui/elements/ColourPicker";`; add `ColourPicker` to the name list in `🎯️targets/⚛️react/📦️packages/🟦️typescript/📥️source/🟦️.ts`.

````tsx
/** 🎨️ The one colour picker: model fields, any typed notation, the saturation and brightness area with its hue strip, harmonies, contrast and the screen eyedropper. */
import * as React from "react";
import { Popover, PopoverContent, PopoverTrigger } from "../🗨️Popover/🟦️.tsx";
import { Button } from "../🔘️Button/🟦️.tsx";
import { useLabel } from "../🏷️Label/🟦️.tsx";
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
  readonly onPreview?: (hex: string) => void;
  readonly onPick: (hex: string) => void;
}

export function ColourPicker({ id, value, label, labelledBy, describedBy, disabled = false, className, sharedBorderCell, onPreview, onPick }: ColourPickerProps) {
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
        <button type="button" id={id} disabled={disabled} aria-label={label ? `${label} ${hex}` : undefined} aria-labelledby={labelledBy} aria-describedby={describedBy} data-slot="colour-picker" data-shared-border-cell={sharedBorderCell ? "" : undefined} className={`flex min-w-0 items-center gap-1 rounded-sm px-1 ${TOUCH} ${EDGE} ${className ?? "w-full"}`}>
          <span aria-hidden="true" className="size-4 shrink-0 border border-border [forced-color-adjust:none]" style={{ backgroundColor: hex }} />
          <span className="truncate font-mono text-sm">{hex}</span>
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
      <span aria-hidden="true" className="pointer-events-none absolute size-3 -translate-x-1/2 -translate-y-1/2 rounded-full border-2 border-white outline outline-1 outline-black" style={{ left: `${x * 100}%`, top: `${y * 100}%` }} />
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

const CHANNEL_KEYS: Readonly<Record<ColourModel, readonly string[]>> = {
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

function Field({ name, value, field, onCommit }: { readonly name: string; readonly value: number; readonly field: { readonly minimum: number; readonly maximum: number; readonly step: number; readonly decimals: number }; readonly onCommit: (value: number) => void }) {
  const label = useLabel(`ui.host.${name}` as never);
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
    <Button text={pickLabel} className={TOUCH} onClick={() => {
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
      {verdicts.aaNormal ? null : fix ? <Button text={fixLabel} className={TOUCH} onClick={() => onPick(fix.rgb)} /> : <p className="text-xs">{noFix}</p>}
    </details>
  );
}
````

Check before pasting (not type-checked): the `Button` props and the `pointer-coarse:` variant of this tree.

### 1.4 `R/🗣️Interpreter/✍️input-views/🟦️.tsx`

Find:
````
import { RecentSwatches, Swatch, recordRecentColor } from "../🎨️swatches/🟦️.tsx";
````
Replace with:
````
import { Swatch, recordRecentColor } from "@semio-tech/ui/elements/ColourPicker/swatches";
````
(add `"./elements/ColourPicker/swatches": "./🧱️elements/🎨️ColourPicker/🎨️swatches/🟦️.tsx",` to `ui/package.json`, and `ColourPicker,` to the existing `@semio-tech/ui-react` import list of this file.)

Find:
````
  const recentColorLabel = useLabel("ui.host.recentColor");

````
Replace with:
````

````

Find:
````
  const inputType = component.kind === "number" ? "number" : component.kind === "date" ? "date" : component.kind === "color" ? "color" : component.kind === "file" ? "file" : "text";
````
Replace with:
````
  if (component.kind === "color") {
    const stored = String(commitOnBlur ? draft : published);
    return (<>
      <ColourPicker id={controlDomId(context, record)} value={/^#[0-9a-fA-F]{6}$/.test(stored) ? stored : "#000000"} label={record.accessibility.label ?? undefined} labelledBy={context.field?.label} describedBy={context.field?.describedBy} disabled={context.controls.disabled(record)}
        onPreview={hex => { if (!commitOnBlur) commitValue(hex); }} onPick={hex => { commitValue(hex); if (continuous) lane.commit(); }} />
      {recovery}
    </>);
  }
  const inputType = component.kind === "number" ? "number" : component.kind === "date" ? "date" : component.kind === "file" ? "file" : "text";
````

Find:
````
      {component.kind === "color" ? <span className="flex w-full min-w-0 flex-col">{input}<RecentSwatches label={recentColorLabel} disabled={context.controls.disabled(record)} onPick={commitValue} /></span> : input}
````
Replace with:
````
      {input}
````
Then delete what became dead: `usePickerRelease` with `picker`/`pickerRef`, and the `component.kind === "color"` arm of the `value=` expression.

### 1.5 The other four native colour inputs

`R/🗣️Interpreter/🎛️declarative-controls/🟦️.tsx`. Find:
````
      const inputType = control.inputKind === "number" ? "number" : control.inputKind === "date" ? "date" : control.inputKind === "color" ? "color" : control.inputKind === "file" ? "file" : "text";
````
Replace with:
````
      if (control.inputKind === "color") return <ColourPicker id={control.id} value={control.value} onPick={commitValue} />;
      const inputType = control.inputKind === "number" ? "number" : control.inputKind === "date" ? "date" : control.inputKind === "file" ? "file" : "text";
````

`🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🕹️control-tree/🟦️.tsx` (import `{ ColourPicker } from "../../🎨️ColourPicker/🟦️.tsx"`). Find:
````
      return <Input id={controlId} type="color" value={def.value} onChange={(e) => def.onChange(e.target.value)} />;
````
Replace with:
````
      return <ColourPicker id={controlId} value={def.value} label={typeof def.meta?.label === "string" ? def.meta.label : def.key} onPreview={def.onChange} onPick={def.onChange} />;
````

`R/📌️ChromePanels/🎨️settings-theme/🟦️.tsx` (add `ColourPicker` to its `@semio-tech/ui-react` import). Find:
````
                <input
                  type="color"
                  data-shared-border-cell=""
                  className={cn(borderElementClass, "h-small w-10 shrink-0 bg-transparent")}
                  value={hex}
                  aria-label={paintKey}
                  aria-describedby={describedBy}
                  aria-invalid={contrast?.warning ? true : undefined}
                  onChange={(event) => host.setThemeAppearancePaint(appearance, group, paintKey, event.target.value, alpha)}
                />
````
Replace with:
````
                <ColourPicker id={rowId} sharedBorderCell className="shrink-0" value={hex} label={paintKey} describedBy={describedBy}
                  onPreview={(next) => host.setThemeAppearancePaint(appearance, group, paintKey, next, alpha)} onPick={(next) => host.setThemeAppearancePaint(appearance, group, paintKey, next, alpha)} />
````
(The contrast warning stays reachable through `aria-describedby`.)

`R/🛠️ShellHelpers/🪟️window-panes/📝️staged-args/🟦️.tsx` (same import). Find:
````
        <input
          id={`${id}.swatch`}
          type="color"
          aria-labelledby={labelledBy}
          data-shared-border-cell=""
          className="h-medium w-medium shrink-0 cursor-pointer bg-transparent p-0"
          value={uiColorHex(rgba, false)}
          disabled={disabled}
          onChange={(event) => {
            const parsed = parseUiColorHex(event.target.value);
            if (parsed) commit([...parsed.slice(0, 3), rgba[3]!]);
          }}
        />
````
Replace with:
````
        <ColourPicker id={`${id}.swatch`} sharedBorderCell className="shrink-0" labelledBy={labelledBy} value={uiColorHex(rgba, false)} disabled={disabled}
          onPick={(next) => { const parsed = parseUiColorHex(next); if (parsed) commit([...parsed.slice(0, 3), rgba[3]!]); }} />
````

The only other `type="color"` in the tree is a fixture inside `🧱️elements/🪢️SharedBorderRow/shared-border.test.tsx`, which stays. Existing tests that fire `change` on a colour input must drive the popup.

## 2. wgpu picker (features 1, 2, 3)

Full code. Only the layout crate needs the colour crate: `W/🧱️layout-stack/📦️packages/🦀️rust/Cargo.toml`, find `ui_styling = { path = "../../../../../🎨️styling/📦️packages/🦀️rust", package = "semio-ui-styling" }` and add below it `semio-ui-contract-colour = { path = "../../../../../🧬️contract/🎨️colour/📦️packages/🦀️rust" }`.

### 2.1 Model, session and layout: `W/🎨️colour-picker-model/🦀️.rs`

Delete `parse_channel`, `ColourField`, `colour_apply_field`, `ColourPopupLayout`, `colour_popup_layout` and `colour_popup_layout_with` (their users are replaced below). Keep the rest. Add beside `use semio_ui_theme::geometry::Rect;`:

````rust
use semio_ui_contract_colour::contrast::{contrast_ratio, contrast_verdicts, nearest_lightness};
use semio_ui_contract_colour::harmony::{harmony, Harmony, HueModel};
use semio_ui_contract_colour::picker::PickerSession;
use semio_ui_contract_colour::spaces::{format_colour, parse_colour, to_rgb, ColourModel};
````
Append:

````rust
pub const PICKER_PANEL: usize = 0;
pub const PICKER_PREVIEW: usize = 1;
pub const PICKER_AREA: usize = 2;
pub const PICKER_STRIP: usize = 3;
pub const PICKER_PALETTE: usize = 4;
pub const PICKER_MODEL: usize = PICKER_PALETTE + COLOUR_SWATCHES.len();
pub const PICKER_TEXT: usize = PICKER_MODEL + 1;
pub const PICKER_FIELD: usize = PICKER_TEXT + 1;
pub const PICKER_STATUS: usize = PICKER_FIELD + 4;
pub const PICKER_EYEDROPPER: usize = PICKER_STATUS + 1;
pub const PICKER_HARMONY: usize = PICKER_EYEDROPPER + 1;
pub const PICKER_CONTRAST: usize = PICKER_HARMONY + 1;
pub const PICKER_RECENT_HEADING: usize = PICKER_CONTRAST + 1;
pub const PICKER_RECENT: usize = PICKER_RECENT_HEADING + 1;
pub const PICKER_EXTRA: usize = PICKER_RECENT + RECENT_COLOUR_CAPACITY;
/// 🎡️ One row per harmony: its name, then at most five colours.
pub const PICKER_HARMONY_CELLS: usize = 36;
/// ♿️ Against field, ratio, five verdicts and the fix button.
pub const PICKER_CONTRAST_CELLS: usize = 8;
const AREA_ROWS: usize = 5;

/// 🎡️ The harmony rows in order, with the key of each name.
pub const PICKER_HARMONIES: [(Harmony, &str); 6] = [(Harmony::Complementary, "harmonyComplementary"), (Harmony::Analogous, "harmonyAnalogous"), (Harmony::Triadic, "harmonyTriadic"), (Harmony::SplitComplementary, "harmonySplit"), (Harmony::Tetradic, "harmonyTetradic"), (Harmony::Monochromatic, "harmonyMonochromatic")];

/// 🎛️ The open popup: the shared session and what only this host remembers about it.
#[derive(Clone)]
pub struct PickerUi {
    pub session: PickerSession,
    pub harmonies: bool,
    pub contrast: bool,
    pub against: [f64; 3],
    pub unreadable: bool,
    published: String,
    opened: String,
}

thread_local! {
    static PICKER: std::cell::RefCell<Option<PickerUi>> = const { std::cell::RefCell::new(None) };
    static MODEL: std::cell::Cell<(ColourModel, bool)> = const { std::cell::Cell::new((ColourModel::Rgb, false)) };
}

fn bytes(rgb: [f64; 3]) -> [u8; 3] {
    rgb.map(|value| (value.clamp(0.0, 1.0) * 255.0).round() as u8)
}

fn hex_of(rgb: [f64; 3]) -> String {
    colour_from_channels(bytes(rgb))
}

/// 🌈️ The sRGB bytes of one hue, saturation and brightness.
pub fn hsb_bytes(hsb: [f64; 3]) -> [u8; 3] {
    bytes(to_rgb(ColourModel::Hsb, &hsb).rgb)
}

/// 🎛️ Runs `work` on the open popup, opening it on `value` first. The session follows the field only when the published value changes, so a drag is not undone by the value it started from.
pub fn with_picker<T>(value: &str, work: impl FnOnce(&mut PickerUi) -> T) -> T {
    PICKER.with(|cell| {
        let mut held = cell.borrow_mut();
        let ui = held.get_or_insert_with(|| {
            let session = PickerSession::new(value, MODEL.get().0);
            PickerUi { opened: session.hex(), published: value.to_string(), session, harmonies: false, contrast: false, against: [1.0; 3], unreadable: false }
        });
        if ui.published != value {
            ui.published = value.to_string();
            ui.session.follow(value);
        }
        work(ui)
    })
}

/// 🎛️ `work` on the popup when one is open.
pub fn with_open_picker<T>(work: impl FnOnce(&mut PickerUi) -> T) -> Option<T> {
    PICKER.with(|cell| cell.borrow_mut().as_mut().map(work))
}

/// 🚪️ Forgets the popup and remembers its colour when it changed.
pub fn close_picker_session() {
    if let Some(ui) = PICKER.with(|cell| cell.borrow_mut().take()) {
        let hex = ui.session.hex();
        if hex != ui.opened {
            record_recent_colour(&hex);
        }
    }
}

/// 🔢️ How many cells the popup holds now.
pub fn colour_popup_cells() -> usize {
    let (harmonies, contrast) = with_open_picker(|ui| (ui.harmonies, ui.contrast)).unwrap_or((false, false));
    PICKER_EXTRA + usize::from(harmonies) * PICKER_HARMONY_CELLS + usize::from(contrast) * PICKER_CONTRAST_CELLS
}

pub fn colour_fix_index(harmonies: bool) -> usize {
    PICKER_EXTRA + usize::from(harmonies) * PICKER_HARMONY_CELLS + PICKER_CONTRAST_CELLS - 1
}

/// 🌈️ Shows the next model and remembers it on this device.
pub fn cycle_colour_model(value: &str) {
    with_picker(value, |ui| {
        let at = ColourModel::ALL.iter().position(|model| *model == ui.session.model()).unwrap_or(0);
        let next = ColourModel::ALL[(at + 1) % ColourModel::ALL.len()];
        ui.session.set_model(next);
        MODEL.set((next, true));
    });
}

pub fn restore_colour_model(id: &str) {
    if let Some(model) = ColourModel::ALL.into_iter().find(|model| model.id() == id) {
        MODEL.set((model, false));
    }
}

pub fn take_unsaved_colour_model() -> Option<&'static str> {
    let (model, unsaved) = MODEL.get();
    MODEL.set((model, false));
    unsaved.then(|| model.id())
}

/// 📝️ Any typed notation as the stored value; a refusal is shown by the status cell.
pub fn commit_typed_colour(text: &str) -> Option<String> {
    let parsed = parse_colour(text).ok();
    with_open_picker(|ui| {
        ui.unreadable = ui.session.set_text(text).is_err();
    });
    parsed.map(|parsed| hex_of(parsed.rgb))
}

/// 🎚️ One channel field, its tag `colour:<index>:<value>`.
pub fn commit_channel(tag: Option<&str>, text: &str) -> Option<String> {
    let (index, current) = tag?.strip_prefix("colour:")?.split_once(':')?;
    let (index, typed) = (index.parse::<usize>().ok()?, text.trim().parse::<f64>().ok()?);
    with_open_picker(|ui| {
        ui.session.follow(current);
        ui.session.set_field(index, typed).then(|| ui.session.hex())
    })
    .flatten()
}

pub fn set_contrast_against(text: &str) {
    if let Ok(parsed) = parse_colour(text) {
        with_open_picker(|ui| ui.against = parsed.rgb);
    }
}

/// ♿️ The contrast of the session colour: ratio, the five verdicts with their keys, and the nearest passing colour.
pub fn picker_contrast(ui: &PickerUi) -> (f64, [(&'static str, bool); 5], Option<[f64; 3]>) {
    let [r, g, b] = ui.session.rgb();
    let ratio = contrast_ratio([r, g, b, 1.0], ui.against);
    let verdicts = contrast_verdicts(ratio);
    let rows = [("contrastAaNormal", verdicts.aa_normal), ("contrastAaLarge", verdicts.aa_large), ("contrastAaGraphics", verdicts.aa_graphics), ("contrastAaaNormal", verdicts.aaa_normal), ("contrastAaaLarge", verdicts.aaa_large)];
    (ratio, rows, nearest_lightness([r, g, b, 1.0], ui.against, 4.5).map(|fix| fix.rgb))
}

/// 🎡️ The colours of one harmony row as stored values, each with whether it lay inside sRGB.
pub fn picker_harmony(ui: &PickerUi, kind: Harmony) -> Vec<(String, bool)> {
    harmony(kind, HueModel::Oklch, ui.session.rgb()).into_iter().map(|colour| (hex_of(colour.rgb), colour.in_gamut)).collect()
}

/// 🖨️ The text field of the session's model.
pub fn picker_notation(ui: &PickerUi) -> String {
    format_colour(ui.session.model(), ui.session.values(), 1.0)
}

/// 📐️ One rect per cell index below `anchor`, else above it, else clamped into the viewport. Harmony and contrast rows open in a second column.
pub fn colour_popup_rects(anchor: Rect, viewport_h: f32, cell: f32, pad: f32, recent: usize, harmonies: bool, contrast: bool) -> Vec<Rect> {
    let columns = COLOUR_SWATCH_COLUMNS as f32;
    let column = cell * columns;
    let palette_rows = COLOUR_SWATCH_ROWS;
    let top_of_palette = 2 + AREA_ROWS;
    let left_rows = top_of_palette + palette_rows + 7 + if recent > 0 { 2 } else { 0 };
    let right_rows = usize::from(harmonies) * PICKER_HARMONIES.len() + usize::from(contrast) * PICKER_CONTRAST_CELLS;
    let width = pad * 2.0 + column + if right_rows > 0 { column + pad } else { 0.0 };
    let height = pad * 2.0 + cell * left_rows.max(right_rows) as f32;
    let below = anchor.y + anchor.h;
    let y = if below + height <= viewport_h { below } else if anchor.y >= height { anchor.y - height } else { (viewport_h - height).max(0.0) };
    let x = anchor.x;
    let none = Rect::new(x, y, 0.0, 0.0);
    let at = |row: usize, col: f32, span: f32, rows: usize| Rect::new(x + pad + col * cell, y + pad + row as f32 * cell, span * cell, rows as f32 * cell);
    let extra = |row: usize, col: f32, span: f32| Rect::new(x + pad * 2.0 + column + col * cell, y + pad + row as f32 * cell, span * cell, cell);
    let mut rects = vec![none; PICKER_EXTRA + usize::from(harmonies) * PICKER_HARMONY_CELLS + usize::from(contrast) * PICKER_CONTRAST_CELLS];
    rects[PICKER_PANEL] = Rect::new(x, y, width, height);
    rects[PICKER_PREVIEW] = at(0, 0.0, columns, 1);
    rects[PICKER_AREA] = at(1, 0.0, columns, AREA_ROWS);
    rects[PICKER_STRIP] = at(1 + AREA_ROWS, 0.0, columns, 1);
    for slot in 0..COLOUR_SWATCHES.len() {
        rects[PICKER_PALETTE + slot] = at(top_of_palette + slot / COLOUR_SWATCH_COLUMNS, (slot % COLOUR_SWATCH_COLUMNS) as f32, 1.0, 1);
    }
    let mut row = top_of_palette + palette_rows;
    rects[PICKER_MODEL] = at(row, 0.0, columns, 1);
    rects[PICKER_TEXT] = at(row + 1, 0.0, columns, 1);
    for channel in 0..4 {
        rects[PICKER_FIELD + channel] = at(row + 2, channel as f32 * 2.0, 2.0, 1);
    }
    for (offset, index) in [PICKER_STATUS, PICKER_EYEDROPPER, PICKER_HARMONY, PICKER_CONTRAST].into_iter().enumerate() {
        rects[index] = at(row + 3 + offset, 0.0, columns, 1);
    }
    row += 7;
    if recent > 0 {
        rects[PICKER_RECENT_HEADING] = at(row, 0.0, columns, 1);
        for slot in 0..recent.min(RECENT_COLOUR_CAPACITY) {
            rects[PICKER_RECENT + slot] = at(row + 1, slot as f32, 1.0, 1);
        }
    }
    let mut index = PICKER_EXTRA;
    let mut side = 0;
    if harmonies {
        for _ in 0..PICKER_HARMONIES.len() {
            rects[index] = extra(side, 0.0, 3.0);
            for slot in 0..5 {
                rects[index + 1 + slot] = extra(side, 3.0 + slot as f32, 1.0);
            }
            index += 6;
            side += 1;
        }
    }
    if contrast {
        for slot in 0..PICKER_CONTRAST_CELLS {
            rects[index + slot] = extra(side + slot, 0.0, columns);
        }
    }
    rects
}

/// 🗣️ The picker's words as `[English, German]`; the caller's locale picks, there is no default.
pub fn picker_text(key: &str) -> [&'static str; 2] {
    match key {
        "colourModel" => ["Model", "Modell"],
        "colourText" => ["Colour value", "Farbwert"],
        "colourArea" => ["Saturation and brightness", "Sättigung und Helligkeit"],
        "colourHue" => ["Hue", "Farbton"],
        "colourSaturation" => ["Saturation", "Sättigung"],
        "colourLightness" => ["Lightness", "Helligkeit (L)"],
        "colourBrightness" => ["Brightness", "Helligkeit"],
        "colourWhiteness" => ["Whiteness", "Weißanteil"],
        "colourBlackness" => ["Blackness", "Schwarzanteil"],
        "colourCyan" => ["Cyan", "Cyan"],
        "colourMagenta" => ["Magenta", "Magenta"],
        "colourYellow" => ["Yellow", "Gelb"],
        "colourKey" => ["Black", "Schwarz"],
        "colourRed" => ["Red", "Rot"],
        "colourGreen" => ["Green", "Grün"],
        "colourBlue" => ["Blue", "Blau"],
        "colourLabA" => ["a (green to red)", "a (Grün bis Rot)"],
        "colourLabB" => ["b (blue to yellow)", "b (Blau bis Gelb)"],
        "colourChroma" => ["Chroma", "Buntheit"],
        "colourOutOfGamut" => ["Outside sRGB; the nearest colour is used.", "Außerhalb von sRGB; die nächste Farbe wird verwendet."],
        "colourUnreadable" => ["This is not a colour.", "Das ist keine Farbe."],
        "colourPalette" => ["Palette", "Palette"],
        "screenEyedropper" => ["Pick from screen", "Vom Bildschirm aufnehmen"],
        "screenEyedropperRefused" => ["The browser did not allow picking from the screen.", "Der Browser hat das Aufnehmen vom Bildschirm nicht erlaubt."],
        "screenEyedropperUnavailable" => ["Picking from the screen is not available in this app.", "Aufnehmen vom Bildschirm ist in dieser App nicht verfügbar."],
        "colourHarmony" => ["Harmonies", "Farbharmonien"],
        "harmonyComplementary" => ["Complementary", "Komplementär"],
        "harmonyAnalogous" => ["Analogous", "Analog"],
        "harmonyTriadic" => ["Triadic", "Triadisch"],
        "harmonySplit" => ["Split complementary", "Geteilt komplementär"],
        "harmonyTetradic" => ["Tetradic", "Tetradisch"],
        "harmonyMonochromatic" => ["Monochromatic", "Monochrom"],
        "colourContrast" => ["Contrast check", "Kontrastprüfung"],
        "contrastAgainst" => ["Against", "Gegen"],
        "contrastRatio" => ["Contrast ratio", "Kontrastverhältnis"],
        "contrastAaNormal" => ["AA, normal text", "AA, normaler Text"],
        "contrastAaLarge" => ["AA, large text", "AA, großer Text"],
        "contrastAaGraphics" => ["AA, graphics", "AA, Grafiken"],
        "contrastAaaNormal" => ["AAA, normal text", "AAA, normaler Text"],
        "contrastAaaLarge" => ["AAA, large text", "AAA, großer Text"],
        "contrastPass" => ["passes", "bestanden"],
        "contrastFail" => ["fails", "nicht bestanden"],
        "contrastFix" => ["Use the nearest passing colour", "Nächste bestehende Farbe verwenden"],
        "contrastNoFix" => ["No lightness of this hue passes.", "Keine Helligkeit dieses Farbtons besteht."],
        "colourAlphaDropped" => ["The typed opacity was not applied. Set it in the Opacity field.", "Die eingegebene Deckkraft wurde nicht übernommen. Stelle sie im Feld „Deckkraft“ ein."],
        "colour" => ["Colour", "Farbe"],
        "recentColour" => ["Recent colour", "Zuletzt verwendete Farbe"],
        "recentColours" => ["Recent colours", "Zuletzt verwendet"],
        _ => ["", ""],
    }
}
````

Host persistence, `R/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🍱️view-chrome/🖼️chrome-frame-and-main-window/🦀️.rs`. Find:
````
        if !self.surfaces.retired_world3d_states.is_empty() {
````
Replace with:
````
        if let Some(model) = semio_ui_wgpu_layout::colour_picker::take_unsaved_colour_model() {
            stored_field_set("semio.color.model", model);
        }
        if !self.surfaces.retired_world3d_states.is_empty() {
````
Find:
````
            self.docs.advance_chrome_preferences_load_step(&mut self.chrome, &mut self.prefs);
````
Replace with:
````
            if let Some(model) = stored_field_get("semio.color.model") {
                semio_ui_wgpu_layout::colour_picker::restore_colour_model(&model);
            }
            self.docs.advance_chrome_preferences_load_step(&mut self.chrome, &mut self.prefs);
````

### 2.2 Popup cells: `W/🖌️paint/🔄️interactive-state-sync/🗓️picker-cells/🦀️.rs`

Find:
````
use semio_ui_wgpu_layout::colour_picker::{colour_channels, colour_popup_layout_with, colour_value, recent_colours, swatch_colour, COLOUR_SWATCHES};
````
Replace with:
````
use semio_ui_wgpu_layout::colour_picker::*;
````
Find:
````
        "color" => {
            let recent = recent_colours().len();
            2 + COLOUR_SWATCHES.len() + 4 + recent + usize::from(recent > 0)
        }
````
Replace with:
````
        "color" => colour_popup_cells(),
````
In `picker_cell` replace the whole `"color" => { … }` arm (it starts at `"color" => {` followed by `let recent = recent_colours();` and ends before `_ => None,`) by:

````rust
        "color" => colour_cell(input, highlighted, anchor, viewport_h, cell, pad, locale, index),
````
and append to the file:

````rust
/// 🫙️ A slot that shows nothing now: no size, no control, so it takes neither focus nor paint.
fn blank(index: usize) -> UiNode {
    UiNode::Stack(UiStackNode { direction: "column".into(), gap: None, padding: None, id: Some(picker_cell_key(index)), children: Vec::new(), presence: UiPresence::default(), activate: None, drop_action: None, drop_overlay: None, menu: None })
}

/// 🏷️ A field cell with the name a reader hears.
fn named(node: UiNode, name: impl Into<String>) -> UiNode {
    match node {
        UiNode::Input(mut input) => {
            input.accessibility_label = Some(Label::data(name.into()));
            UiNode::Input(input)
        }
        other => other,
    }
}

const CHANNEL_KEYS: [(&str, [&str; 4]); 7] = [
    ("rgb", ["colourRed", "colourGreen", "colourBlue", ""]),
    ("hsl", ["colourHue", "colourSaturation", "colourLightness", ""]),
    ("hsb", ["colourHue", "colourSaturation", "colourBrightness", ""]),
    ("hwb", ["colourHue", "colourWhiteness", "colourBlackness", ""]),
    ("cmyk", ["colourCyan", "colourMagenta", "colourYellow", "colourKey"]),
    ("lab", ["colourLightness", "colourLabA", "colourLabB", ""]),
    ("oklch", ["colourLightness", "colourChroma", "colourHue", ""]),
];

#[allow(clippy::too_many_arguments, reason = "one popup context: the field, its highlight, its place and the host's language")]
fn colour_cell(input: &UiInputNode, highlighted: Option<usize>, anchor: Rect, viewport_h: f32, cell: f32, pad: f32, locale: Option<Locale>, index: usize) -> Option<PickerCell> {
    let recent = recent_colours();
    let ui = with_picker(&input.value, |ui| ui.clone());
    let rect = *colour_popup_rects(anchor, viewport_h, cell, pad, recent.len(), ui.harmonies, ui.contrast).get(index)?;
    let german = german(locale);
    let say = |key: &str| picker_text(key)[usize::from(german)];
    let session = &ui.session;
    let hex = session.hex();
    let [hue, saturation, brightness] = session.hsb();
    let note = |text: String| button(index, text, inert(), false, false);
    let field_area = |kind: &str, name: &str| named(field(input, index, kind, format!("{hue:.2} {saturation:.2} {brightness:.2}"), String::new()), say(name));
    let colour = |hex: &str, english: &str, translated: &str| swatch(index, hex, english, translated, locale, &input.on_change);
    let node = match index {
        PICKER_PANEL => panel(index),
        PICKER_PREVIEW => note(hex.clone()),
        PICKER_AREA => field_area("colourArea", "colourArea"),
        PICKER_STRIP => field_area("colourHue", "colourHue"),
        i if i < PICKER_MODEL => colour(COLOUR_SWATCHES[i - PICKER_PALETTE], picker_text("colour")[0], picker_text("colour")[1]),
        PICKER_MODEL => button(index, format!("{}: {}", say("colourModel"), session.model().id().to_uppercase()), inert(), false, true),
        PICKER_TEXT => named(field(input, index, "colourHex", picker_notation(&ui), "blur".into()), say("colourText")),
        i if i < PICKER_STATUS => {
            let channel = i - PICKER_FIELD;
            match session.model().channels().get(channel) {
                Some(spec) => {
                    let keys = CHANNEL_KEYS.iter().find(|(id, _)| *id == session.model().id()).map_or("", |(_, keys)| keys[channel]);
                    let shown = format!("{:.*}", usize::from(spec.decimals), session.values()[channel]);
                    named(field(input, index, "colourChannel", shown, format!("colour:{channel}:{hex}")), say(keys))
                }
                None => blank(index),
            }
        }
        PICKER_STATUS => {
            if ui.unreadable {
                note(say("colourUnreadable").to_string())
            } else if let Some(alpha) = session.alpha_dropped() {
                note(format!("{} (\u{3b1} {:.0} %)", say("colourAlphaDropped"), alpha * 100.0))
            } else if !session.in_gamut() {
                note(say("colourOutOfGamut").to_string())
            } else {
                blank(index)
            }
        }
        PICKER_EYEDROPPER => note(say("screenEyedropperUnavailable").to_string()),
        PICKER_HARMONY => button(index, say("colourHarmony"), inert(), ui.harmonies, true),
        PICKER_CONTRAST => button(index, say("colourContrast"), inert(), ui.contrast, true),
        PICKER_RECENT_HEADING if !recent.is_empty() => note(say("recentColours").to_string()),
        i if (PICKER_RECENT..PICKER_EXTRA).contains(&i) => recent.get(i - PICKER_RECENT).map_or_else(|| blank(index), |hex| colour(hex, picker_text("recentColour")[0], picker_text("recentColour")[1])),
        i if i >= PICKER_EXTRA && ui.harmonies && i < PICKER_EXTRA + PICKER_HARMONY_CELLS => {
            let (row, column) = ((i - PICKER_EXTRA) / 6, (i - PICKER_EXTRA) % 6);
            let (kind, key) = PICKER_HARMONIES[row];
            match column.checked_sub(1) {
                None => note(say(key).to_string()),
                Some(slot) => picker_harmony(&ui, kind).get(slot).map_or_else(|| blank(index), |(hex, inside)| {
                    let outside = |language: usize| if *inside { picker_text(key)[language].to_string() } else { format!("{}, {}", picker_text(key)[language], picker_text("colourOutOfGamut")[language]) };
                    colour(hex, &outside(0), &outside(1))
                }),
            }
        }
        i if i >= PICKER_EXTRA => {
            let slot = i - PICKER_EXTRA - usize::from(ui.harmonies) * PICKER_HARMONY_CELLS;
            let (ratio, rows, fix) = picker_contrast(&ui);
            match slot {
                0 => {
                    let [r, g, b] = ui.against.map(|value| (value * 255.0).round() as u8);
                    named(field(input, index, "colourAgainst", format!("#{r:02x}{g:02x}{b:02x}"), "blur".into()), say("contrastAgainst"))
                }
                1 => note(format!("{} {ratio:.2} : 1", say("contrastRatio"))),
                2..=6 => {
                    let (key, passes) = rows[slot - 2];
                    note(format!("{}: {}", say(key), say(if passes { "contrastPass" } else { "contrastFail" })))
                }
                _ if rows[0].1 => blank(index),
                _ if fix.is_some() => button(index, say("contrastFix"), inert(), false, true),
                _ => note(say("contrastNoFix").to_string()),
            }
        }
        _ => blank(index),
    };
    let chosen = highlighted.is_some_and(|slot| (slot < COLOUR_SWATCHES.len() && index == PICKER_PALETTE + slot) || (slot >= COLOUR_SWATCHES.len() && index == PICKER_RECENT + slot - COLOUR_SWATCHES.len()));
    let rect = if matches!(&node, UiNode::Stack(stack) if stack.activate.is_none()) { Rect::new(rect.x, rect.y, 0.0, 0.0) } else { rect };
    Some(PickerCell { node, rect, focused: chosen })
}
````
`PickerCell.node` of a `field` keeps `on_change` of the owner, as today.

Cells beyond the count must go when a section closes: `W/🖌️paint/🔄️interactive-state-sync/🦀️.rs`. Find:
````
            if cursor.item >= count {
                return cursor.finish();
            }
            cursor.matched = None;
            cursor.child_scan = tree.node(id).and_then(|node| node.first_child);
            cursor.phase = RetainedInteractiveSyncPhase::PickerFind;
````
Replace with:
````
            if cursor.item >= count {
                if tree.composite_rows_of(id) > count {
                    let _ = tree.retire_composite_row_of_step(id);
                    return RetainedInteractiveSyncStep::Pending;
                }
                return cursor.finish();
            }
            cursor.matched = None;
            cursor.child_scan = tree.node(id).and_then(|node| node.first_child);
            cursor.phase = RetainedInteractiveSyncPhase::PickerFind;
````

### 2.3 Painting order and the area and strip

Cells are composite rows of the open owner and already paint and hit-test with popup priority (`is_open_select_popup_row` covers `"color"`). Among themselves they paint in cell index order: panel 0 first, then preview, area, strip, palette, model, text, channels, status, eyedropper, toggles, recent, then the second column. No two visible cells overlap except the panel under all of them.

`W/🖌️paint/🎨️node-painting-with-driver/🎛️control-nodes/🦀️.rs`. Find:
````
    let shown = input_node.display_factor.filter(|_| input_node.input_kind == "number")
````
Replace with:
````
    if matches!(input_node.input_kind.as_str(), "colourArea" | "colourHue") {
        return paint_colour_field_step(input_node, draw, cursor, theme, bounds, presence, flags);
    }
    let shown = input_node.display_factor.filter(|_| input_node.input_kind == "number")
````
Append to that file:

````rust
/// 🌈️ The saturation and brightness area or the hue strip: one row of solid cells per step, then the frame and a two-tone mark.
fn paint_colour_field_step(input_node: &semio_ui_declaration::ui::UiInputNode, draw: &mut DrawList, cursor: &mut RetainedNodePaintCursor, theme: &Theme, bounds: Rect, presence: &UiPresence, flags: NodeFlags) -> RetainedNodePaintStep {
    let mut parts = input_node.value.split(' ').map(|part| part.parse::<f64>().unwrap_or(0.0));
    let hsb: [f64; 3] = std::array::from_fn(|_| parts.next().unwrap_or(0.0));
    let strip = input_node.input_kind == "colourHue";
    let (columns, rows): (u16, u16) = if strip { (36, 1) } else { (24, 16) };
    let (width, height) = (bounds.w / f32::from(columns), bounds.h / f32::from(rows));
    let row = cursor.phase;
    if row > rows {
        return retained_presence_step(draw, bounds, theme, presence);
    }
    let result = retained_fixed_output_budgeted(draw, 64, |draw| {
        if row < rows {
            for column in 0..columns {
                let values = if strip { [f64::from(column) * 10.0 + 5.0, 100.0, 100.0] } else { [hsb[0], f64::from(column) / f64::from(columns - 1) * 100.0, 100.0 - f64::from(row) / f64::from(rows - 1) * 100.0] };
                let [r, g, b] = semio_ui_wgpu_layout::colour_picker::hsb_bytes(values);
                draw.push_solid([bounds.x + f32::from(column) * width, bounds.y + f32::from(row) * height, width, height], Rgba::from_srgb8(r, g, b, 255));
            }
        } else {
            push_control_border(draw, bounds, theme, if focus_ring_visible(flags) { theme.selected } else { theme.border_normal }, Rgba::TRANSPARENT, if focus_ring_visible(flags) { semio_ui_draw_contract::SharedBorderState::Focus } else { semio_ui_draw_contract::SharedBorderState::Normal });
            let (x, y) = if strip { ((hsb[0] / 359.0) as f32, 0.5) } else { ((hsb[1] / 100.0) as f32, (1.0 - hsb[2] / 100.0) as f32) };
            let (x, y) = (bounds.x + x * bounds.w, bounds.y + y * bounds.h);
            draw.push_solid([x - 4.0, y - 4.0, 8.0, 8.0], Rgba::from_srgb8(0, 0, 0, 255));
            draw.push_solid([x - 2.0, y - 2.0, 4.0, 4.0], Rgba::from_srgb8(255, 255, 255, 255));
        }
    });
    cursor.advance(row + 1);
    if result.is_err() { RetainedNodePaintStep::Fault } else { RetainedNodePaintStep::Pending }
}
````
Harmony and contrast rows need no paint code: their swatches are `colorSwatch` inputs, their texts are disabled buttons, their controls buttons and inputs.

### 2.4 Pointer and keys

`W/⚡️events/🧮️control-commit-rules/🦀️.rs`, four edits. Find:
````
    matches!(node, UiNode::Slider(_) | UiNode::Ring(_))
}
````
Replace with:
````
    matches!(node, UiNode::Slider(_) | UiNode::Ring(_)) || matches!(node, UiNode::Input(input) if matches!(input.input_kind.as_str(), "colourArea" | "colourHue"))
}
````
Find:
````
        UiNode::Input(input) if matches!(input.input_kind.as_str(), "file" | "color" | "colorSwatch") => None,
````
Replace with:
````
        UiNode::Input(input) if matches!(input.input_kind.as_str(), "file" | "color" | "colorSwatch" | "colourArea" | "colourHue") => None,
````
Find:
````
                if matches!(input.input_kind.as_str(), "color" | "colourHex" | "colourChannel") {
````
Replace with:
````
                if input.input_kind == "color" {
````
In `native_value_text` find:
````
    use semio_ui_wgpu_layout::colour_picker::{colour_apply_field, colour_value, ColourField};
````
Replace with:
````
    use semio_ui_wgpu_layout::colour_picker::{colour_value, commit_channel, commit_typed_colour, set_contrast_against};
````
and find:
````
        "color" | "colourHex" => Some(colour_value(text)),
        "colourChannel" => Some(commit.and_then(|commit| commit.strip_prefix("colour:")).and_then(|rest| rest.split_once(':')).and_then(|(channel, current)| {
            let field = match channel {
                "r" => ColourField::Red,
                "g" => ColourField::Green,
                _ => ColourField::Blue,
            };
            colour_apply_field(current, field, text)
        })),
````
Replace with:
````
        "color" => Some(colour_value(text)),
        "colourHex" => Some(commit_typed_colour(text)),
        "colourChannel" => Some(commit_channel(commit, text)),
        "colourAgainst" => {
            set_contrast_against(text);
            Some(None)
        }
````

`W/⚡️events/⌨️widget-keyboard-and-commit/🦀️.rs`. Find:
````
        let node = tree.node(id)?;
        if press && matches!(node.spec.0, UiNode::Ring(_)) {
````
Replace with:
````
        let node = tree.node(id)?;
        if let UiNode::Input(input) = &node.spec.0 {
            if matches!(input.input_kind.as_str(), "colourArea" | "colourHue") {
                let (left, top) = (f64::from((x - bounds.x) / bounds.w.max(1.0)), f64::from((y - bounds.y) / bounds.h.max(1.0)));
                let strip = input.input_kind == "colourHue";
                semio_ui_wgpu_layout::colour_picker::with_open_picker(|ui| if strip { ui.session.set_hue_position(left) } else { ui.session.set_area(left, top) });
                let owner = node.parent?;
                tree.mark_dirty(owner, NodeFlags::DIRTY_PAINT);
                return None;
            }
        }
        if press && matches!(node.spec.0, UiNode::Ring(_)) {
````
Find:
````
            UiNode::Input(input) if input.input_kind == "colorSwatch" => {
                semio_ui_wgpu_layout::colour_picker::record_recent_colour(&input.value);
````
Replace with:
````
            UiNode::Input(input) if matches!(input.input_kind.as_str(), "colourArea" | "colourHue") => {
                let Some(owner) = node.parent else { return false };
                self.commit_picker_colour(tree, owner, out)
            }
            UiNode::Input(input) if input.input_kind == "colorSwatch" => {
                semio_ui_wgpu_layout::colour_picker::record_recent_colour(&input.value);
                semio_ui_wgpu_layout::colour_picker::with_open_picker(|ui| ui.session.set_text(&input.value).is_ok());
````
Find:
````
            UiNode::Button(button) => {
                let step = match button.id.as_deref() {
````
Replace with:
````
            UiNode::Button(button) => {
                let colour_cell = button.id.as_deref().and_then(|id| id.strip_prefix("picker.")).and_then(|id| id.parse::<usize>().ok()).zip(node.parent.filter(|parent| tree.node(*parent).is_some_and(|parent| matches!(&parent.spec.0, UiNode::Input(input) if input.input_kind == "color"))));
                if let Some((index, owner)) = colour_cell {
                    return self.colour_button_release(tree, owner, index, out);
                }
                let step = match button.id.as_deref() {
````
Find:
````
    /// ⌨️ The keys of a focused `date` or `color` field
````
Replace with:
````
    /// 🎨️ Fires the owner's change with the session colour and keeps the popup open.
    pub(super) fn commit_picker_colour(&mut self, tree: &mut UiTree, owner: NodeId, out: &mut Vec<UiCommand>) -> bool {
        let Some(UiNode::Input(input)) = tree.node(owner).map(|node| &node.spec.0) else { return false };
        let (change, value) = (input.on_change.clone(), input.value.clone());
        let hex = semio_ui_wgpu_layout::colour_picker::with_picker(&value, |ui| ui.session.hex());
        if let Some(fired) = fired_action(&change, Trigger::Change, DslValue::String(hex)) {
            self.push_app_command(tree, owner, fired, out);
        }
        tree.mark_dirty(owner, NodeFlags::DIRTY_PAINT);
        true
    }

    /// 🔘️ The model, harmony, contrast and fix buttons; every other button cell is text and swallows the press.
    fn colour_button_release(&mut self, tree: &mut UiTree, owner: NodeId, index: usize, out: &mut Vec<UiCommand>) -> bool {
        use semio_ui_wgpu_layout::colour_picker::*;
        let Some(UiNode::Input(input)) = tree.node(owner).map(|node| &node.spec.0) else { return false };
        let value = input.value.clone();
        match index {
            PICKER_MODEL => cycle_colour_model(&value),
            PICKER_HARMONY => with_picker(&value, |ui| ui.harmonies = !ui.harmonies),
            PICKER_CONTRAST => with_picker(&value, |ui| ui.contrast = !ui.contrast),
            _ => {
                let fixed = with_picker(&value, |ui| (ui.contrast && index == colour_fix_index(ui.harmonies)).then(|| picker_contrast(ui).2).flatten().map(|rgb| ui.session.set_rgb(rgb)).is_some());
                return !fixed || self.commit_picker_colour(tree, owner, out);
            }
        }
        tree.mark_dirty(owner, NodeFlags::DIRTY_PAINT);
        true
    }

    /// ⌨️ Keys while focus is in an open colour popup: Tab stays inside it, the area and strip take their arrows, buttons Enter and Space.
    fn route_colour_popup_key(&mut self, tree: &mut UiTree, id: NodeId, key: &str, modifiers: EventModifiers, out: &mut Vec<UiCommand>) -> Option<bool> {
        let is_colour = |tree: &UiTree, id: NodeId| tree.node(id).is_some_and(|node| node.state.open && matches!(&node.spec.0, UiNode::Input(input) if input.input_kind == "color"));
        let owner = if is_colour(tree, id) { id } else { tree.node(id)?.parent.filter(|parent| is_colour(tree, *parent))? };
        if key == "Tab" {
            let committed = if modifiers.shift { self.focus.focus_prev(tree, owner) } else { self.focus.focus_next(tree, owner) };
            if let Some((blurred, fired)) = committed {
                self.push_app_command(tree, blurred, fired, out);
            }
            out.push(UiCommand::FocusChanged { window_id: self.window_id.clone(), node: self.focus.focused });
            return Some(true);
        }
        if owner == id || modifiers.ctrl || modifiers.meta {
            return None;
        }
        let activates = matches!(key, "Enter" | "NumpadEnter" | " ");
        match &tree.node(id)?.spec.0 {
            UiNode::Input(input) if matches!(input.input_kind.as_str(), "colourArea" | "colourHue") => {
                let area = input.input_kind == "colourArea";
                let taken = semio_ui_wgpu_layout::colour_picker::with_open_picker(|ui| if area { ui.session.area_key(key, modifiers.shift) } else { ui.session.hue_key(key, modifiers.shift) }).unwrap_or(false);
                if taken {
                    self.commit_picker_colour(tree, owner, out);
                }
                Some(taken)
            }
            UiNode::Button(_) if activates => Some(self.picker_release(tree, id, out)),
            _ => None,
        }
    }

    /// ⌨️ The keys of a focused `date` or `color` field
````
(the last line is the start of the existing docstring; keep its remaining text after it). Then find:
````
        let Some(id) = self.focus.focused else { return false };
        let Some(node) = tree.node(id) else { return false };
        let UiNode::Input(input) = &node.spec.0 else { return false };
        if input.input_kind == "colorSwatch" {
````
Replace with:
````
        let Some(id) = self.focus.focused else { return false };
        if let Some(handled) = self.route_colour_popup_key(tree, id, key, modifiers, out) {
            return handled;
        }
        let Some(node) = tree.node(id) else { return false };
        let UiNode::Input(input) = &node.spec.0 else { return false };
        if input.input_kind == "colorSwatch" {
````
and find `                    record_recent_colour(&hex);` and add below it `                    semio_ui_wgpu_layout::colour_picker::with_open_picker(|ui| ui.session.set_text(&hex).is_ok());`.

`W/⚡️events/⏱️tooltip-clock-and-overlay-api/🦀️.rs`. Find:
````
                node.state.picker_day = None;
````
Replace with:
````
                node.state.picker_day = None;
                if matches!(&node.spec.0, UiNode::Input(input) if input.input_kind == "color") {
                    semio_ui_wgpu_layout::colour_picker::close_picker_session();
                }
````
Escape is the existing overlay close, which returns focus to the field.

A reader that sets a slider value, `W/⚡️events/🖱️accessibility-and-pointer-dispatch/🦀️.rs`. Find:
````
            AccessibilityUiEvent::Value(value) => {
````
Replace with:
````
            AccessibilityUiEvent::Value(value) => {
                let field = tree.node(target).and_then(|node| match &node.spec.0 {
                    UiNode::Input(input) if matches!(input.input_kind.as_str(), "colourArea" | "colourHue") => Some((node.parent?, input.input_kind == "colourHue")),
                    _ => None,
                });
                if let (Some((owner, strip)), Ok(number)) = (field, value.parse::<f64>()) {
                    semio_ui_wgpu_layout::colour_picker::with_open_picker(|ui| {
                        let [hue, saturation, brightness] = ui.session.hsb();
                        let (hue, saturation) = if strip { (number, saturation) } else { (hue, number) };
                        ui.session.set_hsb(hue, saturation, brightness);
                    });
                    self.commit_picker_colour(tree, owner, &mut commands);
                    return commands;
                }
````
(Check that the arm may return early here.)

### 2.5 Accessibility tree: `W/♿️accessibility/🦀️.rs`

Roles, names, values: one `dialog` named by the host's word for colours; then one node per visible cell in cell order, which is the Tab order.

| Cell | Role | Name | Value | Action |
| --- | --- | --- | --- | --- |
| preview, ratio, verdicts, harmony names, status, eyedropper notice, recent heading | `text` (status: live `polite`) | its text | | none |
| area | `slider` | Saturation and brightness | now = saturation, 0–100, text `"<S> %, <B> %"` | arrows, set value |
| strip | `slider` | Hue | now = hue, 0–359 | arrows, set value |
| palette, recent, harmony swatches | `button`, `pressed` when it is the current colour | host word + hex | | activate: picks and closes |
| model | `button` | `Model: RGB` | | activate: next model |
| text, channels, against | `textbox` | notation, channel name, Against | the draft or value; `invalid` when unreadable | set value |
| harmony, contrast | `button`, `expanded` | section name | | activate |
| fix | `button` | Use the nearest passing colour | | activate |

In `picker_accessibility_nodes` replace the whole `else { … }` branch that starts with `let mut listbox = base("listbox", "listbox", 0);` by:

````rust
    } else {
        use semio_ui_wgpu_layout::colour_picker::{colour_popup_cells, colour_value, with_open_picker, PICKER_AREA, PICKER_PANEL, PICKER_STATUS, PICKER_STRIP, PICKER_TEXT};
        let mut dialog = base("dialog", "dialog", 0);
        dialog.label = Some(names[2].to_string());
        if let Some(panel) = cell(PICKER_PANEL) {
            place(&mut dialog, panel);
        }
        nodes.push(dialog);
        let current = colour_value(&input.value);
        let unreadable = with_open_picker(|ui| ui.unreadable).unwrap_or(false);
        for index in 1..colour_popup_cells() {
            let Some(cell_node) = cell(index) else { continue };
            let mut node = base(&index.to_string(), "text", 1);
            node.focused = cell_node.flags.contains(NodeFlags::FOCUSED);
            let enabled = !record.disabled;
            match &cell_node.spec.0 {
                UiNode::Button(button) => {
                    let active = enabled && button.presence.state != semio_ui_declaration::ui::UiState::Disabled;
                    node.label = Some(button.label.as_str().to_string());
                    if active {
                        node.role = "button".to_string();
                        node.expanded = (index != semio_ui_wgpu_layout::colour_picker::PICKER_MODEL).then_some(button.presence.selected);
                        (node.focusable, node.tabbable, node.actionable) = (true, true, true);
                    } else if index == PICKER_STATUS {
                        node.live = "polite".to_string();
                    }
                }
                UiNode::Input(field) => {
                    node.label = field.accessibility_label.as_ref().map(|label| label.as_str().to_string());
                    (node.focusable, node.tabbable) = (enabled, enabled);
                    match field.input_kind.as_str() {
                        "colorSwatch" => {
                            node.role = "button".to_string();
                            node.pressed = Some(current.as_deref() == Some(field.value.as_str()));
                            node.actionable = enabled;
                        }
                        "colourArea" | "colourHue" => {
                            let mut parts = field.value.split(' ').map(|part| part.parse::<f64>().unwrap_or(0.0));
                            let [hue, saturation, brightness]: [f64; 3] = std::array::from_fn(|_| parts.next().unwrap_or(0.0));
                            node.role = "slider".to_string();
                            node.value_min = Some(0.0);
                            node.value_max = Some(if index == PICKER_STRIP { 359.0 } else { 100.0 });
                            node.value_now = Some(if index == PICKER_AREA { saturation.round() } else { hue.round() });
                            node.value_text = Some(if index == PICKER_AREA { format!("{saturation:.0} %, {brightness:.0} %") } else { format!("{hue:.0}\u{b0}") });
                        }
                        _ => {
                            node.role = "textbox".to_string();
                            node.value_text = Some(cell_node.state.edit.as_ref().map_or_else(|| field.value.clone(), |edit| edit.text.clone()));
                            node.editable = enabled;
                            node.invalid = index == PICKER_TEXT && unreadable;
                        }
                    }
                }
                _ => continue,
            }
            place(&mut node, cell_node);
            nodes.push(node);
        }
    }
````
`label_of` stays used by the date branch.

### 2.6 Keyboard summary and tests

Closed field: Enter, Space, Down open. Open, focus on the field: arrows walk the palette (as today), Tab moves into the popup. Inside: Tab and Shift+Tab cycle field and cells; area: arrows 1 %, Shift and Page 10, Home/End saturation; strip: arrows 1°, Shift 10, Page 30, Home/End; Escape closes and returns focus. Date popups behave as before.

`🧰️framework/🔨️modules/🖱️ui/🧪️tests/📅️picker-models/🦀️.rs`: delete the `ColourField` loop of `colour_fields_make_a_value_or_keep_the_draft` (keep the `swatch_key` loop) and the `fields` rows of its fixture; rewrite `the_colour_popup_holds_every_swatch_inside_the_panel` over `colour_popup_rects(anchor, 900.0, 22.4, 3.2, 8, true, true)` (every non-empty rect inside rect 0); in `recent_colours_follow_…` replace the three layout lines by the same call; in `the_open_popups_mint_…` the count `22` becomes `PICKER_EXTRA`, the swatch index `2` becomes `PICKER_PALETTE`, and the channel assertion uses `PICKER_FIELD + 1`, value `"128"`, commit `"colour:1:#ff8000"`.

## 3. Colour-vision simulation (feature 4)

### 3.1 View option

Window config `DrawingCanvasWindowConfig` (`E/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🎚️config/🦀️.rs`): append `pub vision: String` (`"none" | "protan" | "deutan" | "tritan" | "achroma"`), default `"none".into()`, `pub const DRAWING_VISION_MODES: [&str; 5]`. Every place that lists `keep_tool_active` takes the new field after it: struct, `Default`, `…Diff` (`Option<String>`), `absorb`, `apply`, `is_empty`, `inverse`, `…Set`, `exchange`, `diff`, `admissible` (`DRAWING_VISION_MODES.contains(&vision.as_str())`). Schemas in `🎚️config/🧬️schema`: `🔣️.json` (required + enum), `🔗️.graphql` (`vision: String!`), `🛰️.proto` (next free number), `🟦️.ts` (type, parser, mutation list), fixtures under `🎚️config/🧪️tests`.

Command `setColourVision {value}`: copy `setSnapObjects` through `E/🎮️commands`, `E/🦀️.rs` dispatch, `E/🛂️manifest` (kind `view`), `E/🧾️bounded-commands` (id list, `WindowConfig` lane, and `config.vision = payload.value.clone()` after a membership check), `E/🔏️proof-catalogs`, command-laws list. Option group: new `☑️options/👁️vision/🦀️.rs`, a `WindowMeasure` choice of the five values mounted beside `snapping::measure` (read which choice measure variant exists).

Terminology (`E/🗣️terminology/🦀️.rs`, beside `snap_to_grid`): `colour_vision` "Colour vision"/"Farbsehen", `vision_none` "Normal"/"Normal", `vision_protan` "Protanopia (no red)"/"Protanopie (ohne Rot)", `vision_deutan` "Deuteranopia (no green)"/"Deuteranopie (ohne Grün)", `vision_tritan` "Tritanopia (no blue)"/"Tritanopie (ohne Blau)", `vision_achroma` "Achromatopsia (no colour)"/"Achromatopsie (ohne Farbe)", `vision_unavailable` "Colour-vision simulation is not available at this size"/"Farbsehsimulation ist bei dieser Größe nicht verfügbar".

### 3.2 Scene field

`🧰️framework/🔨️modules/🖱️ui/🎬️scene/🎬️scenes/🖼️plane/🔲️canvas2d-scene/🦀️.rs`: add `pub vision: Option<String>` and `pub vision_unavailable: Option<String>` after `overlay_layers_json` in the struct, `base`, `scene_pack_wire!` (with `#[serde(default)]`), `into_value`, `from_value` (the four anchors all contain `overlay_layers_json`); TS `🎬️scene/📄️documents/🟦️.ts` `readonly vision?: string | null; readonly visionUnavailable?: string | null;`. Draw sets it in `project` of `🖼️canvas/🦀️.rs` after the framing block: `scene.vision=(config.vision!="none").then(||config.vision.clone()); scene.vision_unavailable=scene.vision.as_ref().map(|_|labels.vision_unavailable.as_str().into());`. Exports never read window config, so nothing is exported.

### 3.3 Web, `R/📐️Canvas2dHost/🟦️.tsx`

Find:
````
      <WasmCanvas className="h-full w-full" sessionFactory={sessionFactory} onSessionReady={onSessionReady} />
````
Replace with:
````
      {scene.vision ? <svg aria-hidden="true" width="0" height="0" className="absolute"><filter id={`vision-${node.surfaceId}`} colorInterpolationFilters="linearRGB"><feColorMatrix type="matrix" values={feColorMatrix(visionMatrix(scene.vision as Deficiency, 1)).join(" ")} /></filter></svg> : null}
      <div className="h-full w-full" style={scene.vision ? { filter: `url("#vision-${node.surfaceId}")` } : undefined}>
        <WasmCanvas className="h-full w-full" sessionFactory={sessionFactory} onSessionReady={onSessionReady} />
      </div>
````
with `import { feColorMatrix, visionMatrix, type Deficiency } from "@semio-tech/ui-contract/colour/vision";`. Encode `surfaceId` if it can hold characters that break `url()`.

### 3.4 wgpu: a tint matrix on compositing scopes

**Refusal.** `ScopePool::admit` does not simply refuse over budget: it halves the resolution until the scope fits, and returns `None` only when not even one texture step fits. A canvas-sized scope at half resolution would blur the whole drawing, so a tinted scope counts as refused when it gets no size, a reduced scale or no texture. It is then painted unfiltered and the canvas says so. `WindowMeasure::Select` has no `disabled` field and a paint pass has no path back to the guest, so the measure itself stays enabled; the notice in the canvas is where it shows as unavailable.

`W/🖍️draw/🏷️types/🫥️group-alpha/🦀️.rs`. Find:
````
    pub revision: u64,
    pub settling: bool,
}
````
Replace with:
````
    pub revision: u64,
    pub settling: bool,
    pub tint: Option<[[f32; 3]; 3]>,
}

static TINT_REFUSED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// 🚫️ Whether the last tinted scope had to be painted untinted.
pub fn tint_refused() -> bool {
    TINT_REFUSED.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn set_tint_refused(refused: bool) {
    TINT_REFUSED.store(refused, std::sync::atomic::Ordering::Relaxed);
}
````
`W/🖍️draw/🏷️types/🦀️.rs`: in the `pub use group_alpha::{…}` list add `set_tint_refused, tint_refused,`. Other `CompositeScope {` literals take `tint: None`: `R/🖼️IconRenderHost/🧪️tests/📤️gpu-export/🦀️.rs`.

`W/🖍️draw/🎮️execution/🫥️scope-compositing/🦀️.rs`. Find:
````
    mode: [u32; 4],
}
````
Replace with:
````
    mode: [u32; 4],
    tint: [[f32; 4]; 3],
}
````
(160 bytes; `min_binding_size` already uses `size_of::<Params>()`.) Find:
````
        let Some(size) = pool.admit(full.size, [area.w, area.h], scope.effect.is_some()) else {
            self.scopes.open.push(OpenScope::Inline { group, discard: scope.blend.masks() });
            return Ok(());
        };
````
Replace with:
````
        let admitted = pool.admit(full.size, [area.w, area.h], scope.effect.is_some());
        if scope.tint.is_some() {
            let refused = admitted.is_none_or(|size| size.scale < 1.0);
            semio_ui_draw_contract::set_tint_refused(refused);
            if refused {
                if let Some(size) = admitted {
                    pool.settle(size);
                }
                self.scopes.open.push(OpenScope::Inline { group, discard: false });
                return Ok(());
            }
        }
        let Some(size) = admitted else {
            self.scopes.open.push(OpenScope::Inline { group, discard: scope.blend.masks() });
            return Ok(());
        };
````
Find:
````
        let Some(slot) = self.scope_texture(ScopeTextureKind::Surface, size.texture) else {
            if let Some(pool) = self.scopes.pool.as_mut() {
                pool.settle(size);
            }
````
Replace with:
````
        let Some(slot) = self.scope_texture(ScopeTextureKind::Surface, size.texture) else {
            if let Some(pool) = self.scopes.pool.as_mut() {
                pool.settle(size);
            }
            if scope.tint.is_some() {
                semio_ui_draw_contract::set_tint_refused(true);
            }
````
Find:
````
        let mut shadow_view = source.clone();
````
Replace with:
````
        if let Some(rows) = scope.tint {
            params.tint = rows.map(|[r, g, b]| [r, g, b, 0.0]);
            params.mode[2] = 1;
        }
        let mut shadow_view = source.clone();
````

`W/🖍️draw/🎮️execution/🫥️scope-compositing/🎨️.wgsl`. Find:
````
    mode: vec4<u32>,
}
````
Replace with:
````
    mode: vec4<u32>,
    tint: array<vec4<f32>, 3>,
}
````
Find:
````
        if (source.a > 0.0) { front = source.rgb / source.a; }
````
Replace with:
````
        if (source.a > 0.0) { front = source.rgb / source.a; }
        if (params.mode.z == 1u) {
            let light = decode(front);
            front = encode(clamp(vec3<f32>(dot(params.tint[0].rgb, light), dot(params.tint[1].rgb, light), dot(params.tint[2].rgb, light)), vec3<f32>(0.0), vec3<f32>(1.0)));
        }
````

`R/🎞️Scenes/🎯️targets/🧊️wgpu/🖌️canvas2d/🔷️shape-fills-and-render/🦀️.rs` (the renderer crate gains `semio-ui-contract-colour`). Find:
````
    let mut order = CanvasPaintOrder::open(ctx.draw, inner);
    ctx.draw.push_solid([inner.x, inner.y, inner.w, inner.h], theme.canvas_clear);
````
Replace with:
````
    let tint = canvas.vision.as_deref().and_then(|mode| semio_ui_contract_colour::vision::Deficiency::of(mode)).map(|deficiency| semio_ui_contract_colour::vision::vision_matrix(deficiency, 1.0).map(|row| row.map(|value| value as f32)));
    let vision = tint.map(|tint| ctx.draw.begin_scope(inner, 1.0, semio_ui_draw_contract::CompositeScope { region: [inner.x, inner.y, inner.w, inner.h], blend: semio_ui_draw_contract::ScopeBlend::Normal, effect: None, revision: 0, settling: false, tint: Some(tint) }));
    let mut order = CanvasPaintOrder::open(ctx.draw, inner);
    ctx.draw.push_solid([inner.x, inner.y, inner.w, inner.h], theme.canvas_clear);
````
The two exits `order.close(ctx.draw);` each become:
````rust
        order.close(ctx.draw);
        if let Some(mark) = vision {
            ctx.draw.end_scope(mark);
            if semio_ui_draw_contract::tint_refused() {
                draw_text(ctx, canvas.vision_unavailable.as_deref().unwrap_or_default(), inner.x + theme.padding_standard, inner.y + inner.h - theme.padding_standard, theme.font_size_small, theme.error);
            }
        }
````
(`mark` moves, so each exit is its own branch, as they are today. The notice is drawn after the scope, untinted.) The scope uses one of the 12 group levels.

`Deficiency::of` does not exist yet: add to `C/👁️vision/🦀️.rs` (this session's module)
````rust
impl Deficiency {
    pub fn of(id: &str) -> Option<Self> {
        match id {
            "protan" => Some(Self::Protan),
            "deutan" => Some(Self::Deutan),
            "tritan" => Some(Self::Tritan),
            "achroma" => Some(Self::Achroma),
            _ => None,
        }
    }
}
````
The notice text travels with the scene, already in the user's language: §3.2 adds `vision_unavailable: Option<String>` beside `vision`, set by draw to `labels.vision_unavailable` ("Colour-vision simulation is not available at this size" / "Farbsehsimulation ist bei dieser Größe nicht verfügbar").

Test: render a pure red quad inside a `protan` scope, read back, compare with `simulate_colour` within 2/255; a second case with a pool budget too small asserts `tint_refused()` and an unchanged pixel.

## 4. Stroke gradient and pattern, pattern picker (feature 5)

Which path writes `StrokeStyle.paint` today: none from the editor. `patchLayers strokeColor` clears it (`S/🧬️schema/🧬️mutations/🦀️.rs`, `stroke.paint = None`), the importers set it, and `replace-layer-stroke` carries it. So `edit-fill` gets a stroke target.

### 4.1 `E/🎮️commands/🎨️edit-fill/🦀️.rs`

Find:
````
    pub layer_id: String,
    #[dsl(statements, block)]
````
Replace with:
````
    pub layer_id: String,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub stroke: Option<bool>,
    #[dsl(statements, block)]
````
(before `edit`, so no field follows the block). Find:
````
    let source = semio_s_artifact_draw_drawing_model::layer_base(layer).attributes.fill.as_ref();
````
Replace with:
````
    if payload.stroke == Some(true) {
        let source = semio_s_artifact_draw_drawing_model::layer_base(layer).attributes.stroke.as_ref().ok_or_else(|| Fault::from("drawing.fill.stroke-needs-paint"))?;
        let stroke = semio_s_artifact_draw_drawing_model::fill::stroke_paint::edit_stroke_paint(source, &payload.edit).map_err(Fault::from)?;
        return Ok(Emit::mutations(vec![semio_s_artifact_draw_drawing_style::replace_layer_stroke::mutation::replace_layer_stroke(payload.layer_id.clone().into(), Some(stroke))]));
    }
    let source = semio_s_artifact_draw_drawing_model::layer_base(layer).attributes.fill.as_ref();
````
`🎨️edit-fill/🧬️schema/🔣️.json`: property `"stroke": {"type":"boolean"}`. Constructors `EditFill {` gain `stroke: None` (command-laws, args-bridge tests, utility-laws). Manifest text of `editFill`: "fill or stroke paint" / "Füllung oder Konturfarbe". Fault notice `drawing.fill.stroke-needs-paint`: "Switch the stroke on to paint it." / "Schalte die Kontur ein, um sie zu füllen." Args bridge: no change (`value` overrides already work; `stroke` passes through).

### 4.2 Pattern fields

`S/🧬️schema/🎨️fill/🦀️.rs`: `FillAxis` gains `TileX, TileY, TileAngle, TileScaleX, TileScaleY`; in `FillEdit::Coordinate`, before `let target = …`:

````rust
            if let FillStyle::Pattern { transform, .. } = &mut fill {
                let tile = matches!(axis, FillAxis::TileX | FillAxis::TileY | FillAxis::TileAngle | FillAxis::TileScaleX | FillAxis::TileScaleY);
                if tile {
                    let mut placed = pattern_transform::decompose_pattern_transform(*transform).ok_or("drawing.fill.pattern-invalid")?;
                    *match axis { FillAxis::TileX => &mut placed.x, FillAxis::TileY => &mut placed.y, FillAxis::TileAngle => &mut placed.angle, FillAxis::TileScaleX => &mut placed.scale_x, _ => &mut placed.scale_y } = *value;
                    *transform = pattern_transform::compose_pattern_transform(placed).ok_or("drawing.fill.pattern-invalid")?;
                    return Ok(Some(fill));
                }
            }
````
and `(_, FillAxis::TileX | …) => return Err(…)` is covered by the existing `_` arm. TS `FillEdit` axis union and `editFill` the same (`composePatternTransform`/`decomposePatternTransform`, field names `scaleX`, `scaleY`); `drawing.fill-edit.v1` schema enum gains `tileX … tileScaleY`; add one row to the fill fixture.

### 4.3 Inspector: reuse the fill rows for the stroke

`E/📌️panels/🔍️properties/🦀️.rs`: give `fill_input`, `fill_controls`, `stop_row` a `slot: &str` (`"fill"` or `"stroke"`) after `layer_id`:

- every id literal `drawing-inspector.fill.…` / `{ROOT}.fill.…` becomes `{ROOT}.{slot}.…`;
- every args map gets `("stroke", UiValue bool slot=="stroke")` (both `ui_value_map` calls in `fill_controls`, `fill_input`, `addStop`, `removeStop`);
- the type items skip `none` for `stroke`;
- after the coordinate rows, for `Pattern { transform, .. }` add rows `tileX, tileY, tileAngle, tileScaleX, tileScaleY` from `decompose_pattern_transform(*transform)` with labels below;
- the solid alpha row (`…{slot}.alpha`, label Opacity/Deckkraft) for **both** slots: the picker names this field when it did not apply a typed alpha. For `stroke` it sends `{kind:"alpha"}` through `edit_stroke_paint`, which writes `stroke.color[3]`.

Find:
````
            if !rows.is_empty() { tree = tree.window_section(windows,"drawing-inspector.fill.stops",Some(ui::Label(text(labels.gradient_stops.as_str())?)),true,&rows,|(index,stop)| stop_row(&base.id,*index,stop,stops.len()>2,disabled,labels))?; }
        }
````
Replace with:
````
            if !rows.is_empty() { tree = tree.window_section(windows,"drawing-inspector.fill.stops",Some(ui::Label(text(labels.gradient_stops.as_str())?)),true,&rows,|(index,stop)| stop_row(&base.id,"fill",*index,stop,stops.len()>2,disabled,labels))?; }
        }
        tree = pattern_section(tree,document,&base.id,"fill",base.attributes.fill.as_ref(),disabled,labels,windows)?;
        if let Some(stroke) = base.attributes.stroke.as_ref() {
            let paint = semio_s_artifact_draw_drawing_model::fill::stroke_paint::stroke_fill(stroke);
            tree = tree.window_section(windows,"drawing-inspector.stroke",Some(ui::Label(text(labels.stroke_paint.as_str())?)),true,&[()],|_| fill_controls(&base.id,"stroke",Some(&paint),disabled,labels))?;
            let stops = semio_s_artifact_draw_drawing_model::fill::stops(&paint);
            let rows = stops.iter().enumerate().collect::<Vec<_>>();
            if !rows.is_empty() { tree = tree.window_section(windows,"drawing-inspector.stroke.stops",Some(ui::Label(text(labels.gradient_stops.as_str())?)),true,&rows,|(index,stop)| stop_row(&base.id,"stroke",*index,stop,stops.len()>2,disabled,labels))?; }
            tree = pattern_section(tree,document,&base.id,"stroke",stroke.paint.as_ref(),disabled,labels,windows)?;
        }
````
The field row `strokeColor` must show only for a solid stroke: in `fields()` filter it out when `stroke.paint.is_some()`.

### 4.4 Pattern picker (new function in the same file, or `🔍️properties/🧱️pattern/🦀️.rs`)

````rust
/// 🧱️ The document's images as pattern tiles for `slot`, each with a preview and a name, then the import of a new one.
fn pattern_section(tree: PanelTreeBuilder, document: &DrawingSnapshot, layer_id: &(impl std::fmt::Display + ?Sized), slot: &str, paint: Option<&FillStyle>, disabled: bool, labels: &DrawingPlayLabels, windows: &TreeWindows<'_>) -> UiAssemblyResult<PanelTreeBuilder> {
    if disabled {
        return Ok(tree);
    }
    let chosen = match paint { Some(FillStyle::Pattern { asset, .. }) => Some(asset), _ => None };
    let count = document.assets.len();
    tree.window_indexed_section(windows, &format!("drawing-inspector.{slot}.pattern"), Some(ui::Label(text(labels.fill_pattern.as_str())?)), chosen.is_some(), count + 1, |index| {
        let Some((key, asset)) = document.assets.entry_at(index) else {
            let args = ui_value_map([("assetOnly", ui_value_bool(true))])?;
            return semio_plugin::tree_item_with_action(format!("{ROOT}.{slot}.pattern.import"), ui::Label(text(labels.pattern_import.as_str())?), None, drawing_play_action("importImage", Some(args))?);
        };
        let current = if chosen.is_some_and(|chosen| chosen.to_string_owner() == key.to_string()) { format!(" ({})", labels.pattern_current.as_str()) } else { String::new() };
        let name = format!("{} {}, {} × {}{current}", labels.pattern_image.as_str(), index + 1, asset.width, asset.height);
        let edit = ui_value_map([("kind", ui_value_text("pattern")?), ("asset", ui_value_text(key)?), ("width", ui_value_number(f64::from(asset.width))), ("height", ui_value_number(f64::from(asset.height)))])?;
        let args = ui_value_map([("layerId", ui_value_text(layer_id)?), ("stroke", ui_value_bool(slot == "stroke")), ("edit", edit)])?;
        let apply = semio_plugin::tree_item_with_action(format!("{ROOT}.{slot}.pattern.{index}.apply"), ui::Label(text(labels.pattern_apply.as_str())?), None, drawing_play_action("editFill", Some(args))?)?;
        let preview = semio_plugin::image_with_source(&format!("{ROOT}.{slot}.pattern.{index}.preview"), &preview_source(asset)?, ui::Label(text(&name)?))?;
        let mut row = ui::tree_item(ui::Label(text(&name)?)).default_open(true).try_id(format!("{ROOT}.{slot}.pattern.{index}")).map_err(|_| error())?;
        row = row.try_child(preview).map_err(|_| error())?.try_child(apply).map_err(|_| error())?;
        row.try_build().map_err(|_| error())
    })
}

fn preview_source(asset: &semio_s_artifact_draw_drawing_model::DrawingImageAsset) -> UiAssemblyResult<String> {
    use semio_s_artifact_draw_drawing_model::thumbnail::{thumbnail, THUMBNAIL_EDGE};
    let (width, height, pixels) = thumbnail(asset.width, asset.height, THUMBNAIL_EDGE, |index| asset.samples.get(index).copied().unwrap_or([0; 4])).ok_or_else(error)?;
    let png = semio_framework_pixels::encode_png(&semio_framework_pixels::RasterImage { width, height, pixels }).map_err(|_| error())?;
    Ok(format!("data:image/png;base64,{}", semio_framework_value::bytes::encode_base64(&png)))
}
````
Verify: the type of the map key from `entry_at` (the comparison with `chosen`), `window_indexed_section` closure signature, `PagedList::get`, (`ui_value_bool` is already used in this file), the pixels dependency of the editor crate. A preview reads at most 36 864 samples.

### 4.5 Import as asset only

`ImportImage` gains `#[value(default)] pub asset_only: Option<bool>` (last). `asks_for_replacement` → also true for `payload.is_empty() && asset_only == Some(true)`, and `request_at` for that case passes `{"assetOnly": true}` (`accept` unchanged). In `🧵️publication/🦀️.rs` phase 5: `self.phase = if input.asset_only == Some(true) { 14 } else { 6 };` (no layer, no selection write). Every `ImportImage {` literal gains `asset_only: None` (command-laws, two test files).

### 4.6 Terminology

`stroke_paint` "Stroke Paint"/"Konturfüllung", `pattern_image` "Image"/"Bild", `pattern_apply` "Use as pattern"/"Als Muster verwenden", `pattern_import` "Import image"/"Bild importieren", `pattern_current` "current"/"aktuell", `tile_x` "Tile Offset X"/"Kachelversatz X", `tile_y` "Tile Offset Y"/"Kachelversatz Y", `tile_angle` "Tile Angle"/"Kachelwinkel", `tile_scale_x` "Tile Scale X"/"Kachelskalierung X", `tile_scale_y` "Tile Scale Y"/"Kachelskalierung Y".

Tests: `🔍️properties/🧪️tests/🎛️selection/🦀️.rs` calls `fill_controls`/`stop_row` (add `"fill"`); add a stroke case asserting `"stroke": true` in every action, and a pattern case asserting one image with its name per asset.

## 5. Swatch library section (feature 6; after batches 3 and 4)

New `E/📌️panels/🔍️properties/📚️swatches/🦀️.rs`, mounted like `📏️guides`, rendered with and without a selection. One command `editSwatches {edit, layerIds?}` (`E/🎮️commands/📚️edit-swatches`), `edit` a tagged record turned into the events of `🎨️plan-swatch-schema.md`, one command = one undo step:

| `edit.kind` | Fields | Events |
| --- | --- | --- |
| `addGroup` | `name` | `create-swatch-group` |
| `renameGroup`, `removeGroup` | `groupId`, `name?` | rename / delete |
| `addSwatch` | `groupId, color` | `create-swatches` (name = hex) |
| `addFromSelection` | `groupId` | `create-swatches` of `swatch_extraction` colours not already in the group |
| `rename`, `recolour`, `move`, `remove` | `swatchId` + `name`/`color`/`groupId,index` | the matching event |
| `setGlobal` | `swatchId, global` | `set-swatch-global` |
| `apply` | `swatchId, slot` (`fill`/`stroke`), `layerIds` | per layer `replace-layer-fill`/`-stroke` with the swatch colour and, if global, `swatch` |

Ids come from `prepare_identity`. Rows, per group (`window_section` `drawing-inspector.swatches.<group>`): name text field (commit on blur), delete group, "Add colours of the selection", "Add colour"; per swatch: a `colorSwatch` input (apply to fill), "Apply to stroke", name field, colour input (recolour), global toggle, move up / down, move to next group, delete. Every control carries the swatch name in its accessible label ("Fill with Ocean" / "Mit Ozean füllen"). Keyboard reorder is the up/down buttons; no drag in this step.

Terminology: `swatches` "Swatches"/"Farbfelder", `swatch_group_add` "Add group"/"Gruppe hinzufügen", `swatch_group_name` "Group name"/"Gruppenname", `swatch_group_delete` "Delete group"/"Gruppe löschen", `swatch_add` "Add colour"/"Farbe hinzufügen", `swatch_from_selection` "Add colours of the selection"/"Farben der Auswahl hinzufügen", `swatch_fill` "Fill with"/"Füllen mit", `swatch_stroke` "Stroke with"/"Kontur in", `swatch_name` "Name"/"Name", `swatch_colour` "Colour"/"Farbe", `swatch_global` "Global colour"/"Globale Farbe", `swatch_up` "Move up"/"Nach oben", `swatch_down` "Move down"/"Nach unten", `swatch_next_group` "Move to next group"/"In nächste Gruppe", `swatch_delete` "Delete swatch"/"Farbfeld löschen", `swatch_empty` "No swatches yet"/"Noch keine Farbfelder".

### 5.1 Keyboard, empty state, locks, mixed selection

- **Keyboard.** Tab order per group: name, delete group, add from selection, add colour; per swatch: swatch (Enter/Space applies to fill), apply to stroke, name, colour, global, up, down, next group, delete. Name fields commit on Enter or blur, Escape restores. After delete, focus moves to the next swatch, else the previous, else the group's "Add colour". After move, focus follows the swatch. Up is disabled on the first, down on the last, "next group" with one group.
- **Empty.** No group: one line "No swatches yet" and "Add group". A group without swatches: the same line under its header with "Add colour" and "Add colours of the selection" (the latter disabled without a selection).
- **Library edits need no selection** and are not affected by layer locks: rename, move, add, delete. `recolour`, delete and global-off of a global swatch also repaint linked layers, **locked ones included**: a link is the author's earlier choice, and a locked layer that did not follow would hold a stale link, which the document may not contain. The row says how many locked layers will change ("2 locked layers follow this colour" / "2 gesperrte Ebenen folgen dieser Farbe").
- **Apply** to a selection: locked layers and layers without the slot (groups, images for stroke where not offered) are skipped; if nothing remains the buttons are disabled with the description "All selected layers are locked" / "Alle ausgewählten Ebenen sind gesperrt". A partly locked selection applies to the rest and announces "Applied to 3 layers, 1 locked layer skipped" / "Auf 3 Ebenen angewendet, 1 gesperrte Ebene übersprungen". One command, one undo step. Apply to stroke on a layer without a stroke switches it on with width 1, as `strokeEnabled` does.
- **Mixed selection** (different paints): apply simply overwrites; no swatch is marked current. A swatch is marked current (`pressed`) only when every unlocked selected layer's solid fill links to it. "Add colours of the selection" takes all distinct fill, stop and stroke colours of all selected layers, locked ones included (reading changes nothing).

## Prose anchors, each counted once in the tree of 2026-12-23

| Plan place | File | Exact text | Matches |
| --- | --- | --- | --- |
| §0 mount picker | `🧰️framework/🔨️modules/🖱️ui/🧬️contract/🎨️colour/🦀️.rs` | `` pub mod vision; `` | 1 |
| §0 package export | `🧰️framework/🔨️modules/🖱️ui/🧬️contract/package.json` | `` "./component": "./🧩️component/🟦️.ts", `` | 1 |
| §0 mount fill modules | `S/🧬️schema/🎨️fill/🦀️.rs` | `` pub mod swatches; `` | 1 |
| §0 thumbnail mount (beside) | `S/🧬️schema/🦀️.rs` | `` pub mod image_crop; `` | 1 |
| §1.1 English label line | `🧰️framework/🔨️modules/🖱️ui/🌐️i18n/🧩️content-hosts/🟦️.ts` | `` recentColor: { label: { normal: "Recent colour", beginner: "Recent colour" } }, `` | 1 |
| §1.1 German label line | `🧰️framework/🔨️modules/🖱️ui/🌐️i18n/🧩️content-hosts/🟦️.ts` | `` recentColor: { label: { normal: "Zuletzt `` | 1 |
| §1.1 label type | `🧰️framework/🔨️modules/🖱️ui/🧱️elements/📚️I18n/🟦️.tsx` | `` readonly recentColor: UiLabelValue; `` | 1 |
| §1.3 element export (beside) | `🧰️framework/🔨️modules/🖱️ui/package.json` | `` "./elements/Collapsible": "./🧱️elements/↕️Collapsible/🟦️.tsx", `` | 1 |
| §1.3 React re-export (beside) | `🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/📚️component-exports/🟦️.ts` | `` export { Button, type ButtonProps }; `` | 1 |
| §2.4 palette pick | `W/⚡️events/⌨️widget-keyboard-and-commit/🦀️.rs` | `` record_recent_colour(&hex); `` | 1 |
| §2.5 colour branch start | `W/♿️accessibility/🦀️.rs` | `` let mut listbox = base("listbox", "listbox", 0); `` | 1 |
| §3.1 terminology (beside) | `S/✏️editor/🗣️terminology/🦀️.rs` | `` snap_to_grid: native_en "Snap to Grid" `` | 1 |
| §3.2 scene struct field | `🧰️framework/🔨️modules/🖱️ui/🎬️scene/🎬️scenes/🖼️plane/🔲️canvas2d-scene/🦀️.rs` | `` pub overlay_layers_json: Option<String>, `` | 1 |
| §3.2 pack wire | `🧰️framework/🔨️modules/🖱️ui/🎬️scene/🎬️scenes/🖼️plane/🔲️canvas2d-scene/🦀️.rs` | `` overlay_layers_json: Option<String>,⏎    #[serde(default)]⏎    lanes `` | 1 |
| §3.2 into_value | `🧰️framework/🔨️modules/🖱️ui/🎬️scene/🎬️scenes/🖼️plane/🔲️canvas2d-scene/🦀️.rs` | `` value_push_option(&mut entries, "overlayLayersJson", &self.overlay_layers_json); `` | 1 |
| §3.2 from_value | `🧰️framework/🔨️modules/🖱️ui/🎬️scene/🎬️scenes/🖼️plane/🔲️canvas2d-scene/🦀️.rs` | `` overlay_layers_json: value_decode_option(&entries, "overlayLayersJson")?, `` | 1 |
| §3.2 base() | `🧰️framework/🔨️modules/🖱️ui/🎬️scene/🎬️scenes/🖼️plane/🔲️canvas2d-scene/🦀️.rs` | `` overlay_layers_json: None, `` | 1 |
| §3.2 TS scene | `🧰️framework/🔨️modules/🖱️ui/🎬️scene/📄️documents/🟦️.ts` | `` readonly overlayLayersJson?: string \| null; `` | 1 |
| §4.2 coordinate target | `S/🧬️schema/🎨️fill/🦀️.rs` | `` let target = match (&mut fill,axis) { `` | 1 |
| §4.3 stroke colour field | `S/✏️editor/📌️panels/🔍️properties/🦀️.rs` | `` ("strokeColor", labels.stroke_color, `` | 1 |
| §4.3 fill_input | `S/✏️editor/📌️panels/🔍️properties/🦀️.rs` | `` fn fill_input( `` | 1 |
| §4.3 fill_controls | `S/✏️editor/📌️panels/🔍️properties/🦀️.rs` | `` pub fn fill_controls( `` | 1 |
| §4.3 stop_row | `S/✏️editor/📌️panels/🔍️properties/🦀️.rs` | `` pub fn stop_row( `` | 1 |
| §4.5 command record end | `S/✏️editor/🎮️commands/📥️import-image/🦀️.rs` | `` pub replace_id:Option<String>} `` | 1 |
| §4.5 publication phase 5 | `S/✏️editor/🎮️commands/📥️import-image/🧵️publication/🦀️.rs` | `` asset:self.asset.take().unwrap()}));self.phase=6;}, `` | 1 |

Prose places without a single text anchor: the `keep_tool_active` sites of §3.1 (follow each occurrence of that name), the four other `overlay_layers_json` sites listed above, and the `ImportImage {` literals of §4.5 (search that text).
