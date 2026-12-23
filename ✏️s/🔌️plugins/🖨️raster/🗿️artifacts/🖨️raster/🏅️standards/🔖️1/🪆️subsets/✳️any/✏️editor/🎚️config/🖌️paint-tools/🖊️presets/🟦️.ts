/** 🖊️ Brush presets, twin of the Rust `🦀️.rs`: the user's presets as one `size:hardness:opacity:flags:name` line each. */

export type BrushPreset = { readonly name: string; readonly size: number; readonly hardness: number; readonly opacity: number; readonly pressureSize: boolean; readonly pressureOpacity: boolean };
export const BRUSH_PRESET_MAXIMUM = 24;
export const BRUSH_PRESET_NAME_MAXIMUM = 40;

/** 🎯️ The preset with every number on the grid its text form keeps. */
export function brushPreset(name: string, size: number, hardness: number, opacity: number, pressureSize: boolean, pressureOpacity: boolean): BrushPreset {
  const unit = (value: number) => Math.round(Math.max(0, Math.min(1, value)) * 1000) / 1000;
  return { name, size: Math.round(Math.max(0.1, Math.min(4096, size)) * 100) / 100, hardness: unit(hardness), opacity: unit(opacity), pressureSize, pressureOpacity };
}

export const BUILT_IN_BRUSH_PRESETS: readonly BrushPreset[] = [brushPreset("fine", 3, 1, 1, true, false), brushPreset("soft", 48, 0, 1, true, false), brushPreset("hard", 24, 1, 1, true, false), brushPreset("airbrush", 96, 0, 0.2, false, true)];

const sameBrush = (a: BrushPreset, b: BrushPreset) => a.size === b.size && a.hardness === b.hardness && a.opacity === b.opacity && a.pressureSize === b.pressureSize && a.pressureOpacity === b.pressureOpacity;
const validName = (name: string) => name.length > 0 && name.trim() === name && [...name].length <= BRUSH_PRESET_NAME_MAXIMUM && !/\p{Cc}/u.test(name) && !BUILT_IN_BRUSH_PRESETS.some((preset) => preset.name === name);

/** 🔎️ The user's presets of the text form, `null` unless every line is well formed and every name is used once. */
export function parseBrushPresets(text: string): BrushPreset[] | null {
  const presets: BrushPreset[] = [];
  for (const line of text === "" ? [] : text.split("\n")) {
    const match = /^(\d+):(\d+):(\d+):([0-3]):(.*)$/su.exec(line);
    if (!match) return null;
    const [size, hardness, opacity, flags] = match.slice(1, 5).map(Number) as [number, number, number, number], name = match[5]!;
    if (size < 10 || size > 409600 || hardness > 1000 || opacity > 1000 || !validName(name) || presets.length === BRUSH_PRESET_MAXIMUM || presets.some((preset) => preset.name === name)) return null;
    presets.push(brushPreset(name, size / 100, hardness / 1000, opacity / 1000, (flags & 1) !== 0, (flags & 2) !== 0));
  }
  return presets;
}

export function brushPresetsText(presets: readonly BrushPreset[]): string {
  return presets.map((p) => `${Math.round(p.size * 100)}:${Math.round(p.hardness * 1000)}:${Math.round(p.opacity * 1000)}:${Number(p.pressureSize) | (Number(p.pressureOpacity) << 1)}:${p.name}`).join("\n");
}

export function allBrushPresets(text: string): BrushPreset[] {
  return [...BUILT_IN_BRUSH_PRESETS, ...(parseBrushPresets(text) ?? [])];
}

export function automaticPresetName(brush: BrushPreset): string {
  return `${brush.size} px ${Math.round(brush.hardness * 100)}/${Math.round(brush.opacity * 100)}`;
}

/** 💾️ The text after saving `brush`, `null` for a name that cannot be taken and for one preset too many. */
export function saveBrushPreset(text: string, brush: BrushPreset): string | null {
  const presets = parseBrushPresets(text);
  if (!presets || !validName(brush.name)) return null;
  const at = presets.findIndex((preset) => preset.name === brush.name);
  if (at >= 0) presets[at] = brush;
  else if (presets.length < BRUSH_PRESET_MAXIMUM) presets.push(brush);
  else return null;
  return brushPresetsText(presets);
}

export function deleteBrushPreset(text: string, name: string): string | null {
  const presets = parseBrushPresets(text);
  if (!presets || !presets.some((preset) => preset.name === name)) return null;
  return brushPresetsText(presets.filter((preset) => preset.name !== name));
}

export function steppedBrushPreset(presets: readonly BrushPreset[], current: BrushPreset, forward: boolean): BrushPreset | undefined {
  const at = presets.findIndex((preset) => sameBrush(preset, current)), count = presets.length;
  return presets[at >= 0 ? (at + (forward ? 1 : count - 1)) % count : forward ? 0 : count - 1];
}
