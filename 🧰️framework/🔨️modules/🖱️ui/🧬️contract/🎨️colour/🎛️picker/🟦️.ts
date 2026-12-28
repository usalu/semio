/** 🎛️ One editing session of a colour picker, shared by every renderer; twin of the Rust module. */
import { COLOUR_CHANNELS, fromRgb, parseColour, toRgb, type ColourModel, type ColourRefusal, type Rgb } from "../🌈️spaces/🟦️.ts";

/** 👣️ One arrow key on the area or the strip, in percent or degrees. */
export const PICKER_STEP = 1;
/** 🏃️ The same arrow with Shift, and Page keys on the area. */
export const PICKER_PAGE_STEP = 10;
/** 🏃️ Page keys on the hue strip, in degrees. */
export const PICKER_HUE_PAGE_STEP = 30;
/** 🌈️ The models in the order a picker offers them. */
export const PICKER_MODELS: readonly ColourModel[] = ["rgb", "hsl", "hsb", "hwb", "cmyk", "lab", "oklch"];

/** 🎛️ The state of one open picker. Every model keeps its own field values, so what sRGB cannot determine survives model switches. */
export interface PickerSession {
  readonly model: ColourModel;
  readonly rgb: Rgb;
  readonly fields: Readonly<Record<ColourModel, readonly number[]>>;
  readonly inGamut: boolean;
  readonly alphaDropped: number | null;
}

const hued = (model: ColourModel): boolean => model === "hsl" || model === "hsb" || model === "hwb";
const unit = (value: number): number => (Number.isFinite(value) ? Math.min(1, Math.max(0, value)) : 0);
const bounded = (value: number, maximum: number): number => (Number.isFinite(value) ? Math.min(maximum, Math.max(0, value)) : 0);
const turned = (value: number, turn: number): number => ((value % turn) + turn) % turn;

function applied(session: PickerSession, source: ColourModel, values: readonly number[], rgb: Rgb, inGamut: boolean): PickerSession {
  const hue = hued(source) ? values[0] : undefined;
  const fields = Object.fromEntries(PICKER_MODELS.map(model => {
    if (model === source) return [model, values];
    const previous = [...session.fields[model]];
    if (hue !== undefined && hued(model)) previous[0] = hue;
    return [model, fromRgb(model, rgb, previous)];
  })) as unknown as Record<ColourModel, readonly number[]>;
  return { model: session.model, rgb, fields, inGamut, alphaDropped: null };
}

/** 📝️ Any notation of `parseColour`; an alpha below 1 is not applied but reported as `alphaDropped`. A refusal changes nothing. */
export function setPickerText(session: PickerSession, text: string): PickerSession | { readonly refusal: ColourRefusal } {
  const parsed = parseColour(text);
  if ("refusal" in parsed) return parsed;
  return { ...applied(session, parsed.model, parsed.values, parsed.rgb, parsed.inGamut), alphaDropped: parsed.alpha < 1 ? parsed.alpha : null };
}

/** 🚪️ Opens on a typed colour (black when it is none) showing `model`. */
export function openPicker(value: string, model: ColourModel): PickerSession {
  const fields = Object.fromEntries(PICKER_MODELS.map(entry => [entry, fromRgb(entry, [0, 0, 0])])) as unknown as Record<ColourModel, readonly number[]>;
  const black: PickerSession = { model, rgb: [0, 0, 0], fields, inGamut: true, alphaDropped: null };
  const opened = setPickerText(black, value);
  return "refusal" in opened ? black : opened;
}

/** 🔢️ The stored value: `#rrggbb`, lower case. */
export function pickerHex(session: PickerSession): string {
  return `#${session.rgb.map(channel => Math.round(unit(channel) * 255).toString(16).padStart(2, "0")).join("")}`;
}

/** 🎚️ The field values of the shown model. */
export function pickerValues(session: PickerSession): readonly number[] {
  return session.fields[session.model];
}

/** 📍️ The area mark as fractions from the left and the top. */
export function pickerAreaPosition(session: PickerSession): readonly [number, number] {
  return [session.fields.hsb[1]! / 100, 1 - session.fields.hsb[2]! / 100];
}

export function setPickerModel(session: PickerSession, model: ColourModel): PickerSession {
  return { ...session, model };
}

/** 🔄️ Follows the host's published value; the session's own value changes nothing. */
export function followPicker(session: PickerSession, value: string): PickerSession {
  if (value === pickerHex(session)) return session;
  const followed = setPickerText(session, value);
  return "refusal" in followed ? session : followed;
}

/** 🎚️ One field of the shown model; an unknown field or a value that is not finite changes nothing. */
export function setPickerField(session: PickerSession, index: number, value: number): PickerSession {
  const field = COLOUR_CHANNELS[session.model][index];
  if (!field || !Number.isFinite(value)) return session;
  const next = field.wrap ? turned(value, field.maximum) : Math.min(field.maximum, Math.max(field.minimum, value));
  const values = pickerValues(session).map((old, at) => (at === index ? next : old));
  const colour = toRgb(session.model, values);
  return applied(session, session.model, values, colour.rgb, colour.inGamut);
}

/** 🌈️ Hue in degrees, saturation and brightness in percent. */
export function setPickerHsb(session: PickerSession, hue: number, saturation: number, brightness: number): PickerSession {
  const values = [turned(Number.isFinite(hue) ? hue : 0, 360), bounded(saturation, 100), bounded(brightness, 100)];
  return applied(session, "hsb", values, toRgb("hsb", values).rgb, true);
}

/** 🖱️ A press in the area: fractions from the left and the top. */
export function setPickerArea(session: PickerSession, x: number, y: number): PickerSession {
  return setPickerHsb(session, session.fields.hsb[0]!, x * 100, (1 - y) * 100);
}

/** 🖱️ A press on the hue strip: the fraction along it, the far end staying below a full turn. */
export function setPickerHuePosition(session: PickerSession, position: number): PickerSession {
  return setPickerHsb(session, unit(position) * 359, session.fields.hsb[1]!, session.fields.hsb[2]!);
}

/** 🎨️ A colour picked from a swatch, a harmony, a contrast fix or the screen. */
export function setPickerRgb(session: PickerSession, rgb: Rgb): PickerSession {
  const next: Rgb = [unit(rgb[0]), unit(rgb[1]), unit(rgb[2])];
  return applied(session, "rgb", next.map(value => value * 255), next, true);
}

/** ⌨️ Keys of the focused area; `null` for a key the area does not take. */
export function pickerAreaKey(session: PickerSession, key: string, shift: boolean): PickerSession | null {
  const [hue, saturation, brightness] = session.fields.hsb as readonly [number, number, number];
  const step = shift ? PICKER_PAGE_STEP : PICKER_STEP;
  const moves: Readonly<Record<string, readonly [number, number]>> = {
    ArrowLeft: [saturation - step, brightness],
    ArrowRight: [saturation + step, brightness],
    ArrowUp: [saturation, brightness + step],
    ArrowDown: [saturation, brightness - step],
    PageUp: [saturation, brightness + PICKER_PAGE_STEP],
    PageDown: [saturation, brightness - PICKER_PAGE_STEP],
    Home: [0, brightness],
    End: [100, brightness],
  };
  const move = Object.hasOwn(moves, key) ? moves[key] : undefined;
  return move ? setPickerHsb(session, hue, move[0], move[1]) : null;
}

/** ⌨️ Keys of the focused hue strip; it stops at 0 and 359. */
export function pickerHueKey(session: PickerSession, key: string, shift: boolean): PickerSession | null {
  const [hue, saturation, brightness] = session.fields.hsb as readonly [number, number, number];
  const step = shift ? PICKER_PAGE_STEP : PICKER_STEP;
  const moves: Readonly<Record<string, number>> = {
    ArrowLeft: hue - step,
    ArrowDown: hue - step,
    ArrowRight: hue + step,
    ArrowUp: hue + step,
    PageDown: hue - PICKER_HUE_PAGE_STEP,
    PageUp: hue + PICKER_HUE_PAGE_STEP,
    Home: 0,
    End: 359,
  };
  const move = Object.hasOwn(moves, key) ? moves[key] : undefined;
  return move === undefined ? null : setPickerHsb(session, Math.min(359, Math.max(0, move)), saturation, brightness);
}
