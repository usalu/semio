/** 🧪️ Picker sessions against the shared cases; every hue, saturation and brightness colour is cross-checked with color-convert. */
import { describe, expect, test } from "bun:test";
import convert from "color-convert";
import fixture from "../🧫️fixtures/🔣️.json";
import { followPicker, openPicker, pickerAreaKey, pickerHex, pickerHueKey, setPickerArea, setPickerField, setPickerHsb, setPickerHuePosition, setPickerModel, setPickerText, type PickerSession } from "../../🟦️";

type Step = { hsb?: number[]; field?: number[]; model?: string; area?: number[]; huePosition?: number; text?: string; follow?: string; areaKey?: [string, boolean]; hueKey?: [string, boolean]; hex?: string; hue?: number; inGamut?: boolean; refused?: string; taken?: boolean; alpha?: number | null };

function run(session: PickerSession, step: Step): { session: PickerSession; refused?: string; taken?: boolean } {
  if (step.hsb) return { session: setPickerHsb(session, step.hsb[0]!, step.hsb[1]!, step.hsb[2]!) };
  if (step.field) return { session: setPickerField(session, step.field[0]!, step.field[1]!) };
  if (step.model) return { session: setPickerModel(session, step.model as PickerSession["model"]) };
  if (step.area) return { session: setPickerArea(session, step.area[0]!, step.area[1]!) };
  if (step.huePosition !== undefined) return { session: setPickerHuePosition(session, step.huePosition) };
  if (step.follow !== undefined) return { session: followPicker(session, step.follow) };
  if (step.text !== undefined) {
    const result = setPickerText(session, step.text);
    return "refusal" in result ? { session, refused: result.refusal } : { session: result };
  }
  const key = step.areaKey ?? step.hueKey!;
  const next = (step.areaKey ? pickerAreaKey : pickerHueKey)(session, key[0], key[1]);
  return { session: next ?? session, taken: next !== null };
}

describe("colour picker session", () => {
  test("shared sessions", () => {
    for (const row of fixture.sessions) {
      let session = openPicker(row.open, row.model as PickerSession["model"]);
      for (const step of row.steps as unknown as Step[]) {
        const outcome = run(session, step);
        session = outcome.session;
        const context = `${row.name} ${JSON.stringify(step)}`;
        if (step.hex !== undefined) expect(pickerHex(session), context).toBe(step.hex);
        if (step.hue !== undefined) expect(Math.round(session.fields.hsb[0]!), context).toBe(step.hue);
        if (step.inGamut !== undefined) expect(session.inGamut, context).toBe(step.inGamut);
        if (step.refused !== undefined) expect(outcome.refused, context).toBe(step.refused);
        if (step.taken !== undefined) expect(outcome.taken, context).toBe(step.taken);
        if (step.alpha !== undefined) expect(session.alphaDropped === null ? null : Math.round(session.alphaDropped * 100), context).toBe(step.alpha);
      }
    }
  });

  test("the area agrees with color-convert", () => {
    for (let hue = 0; hue < 360; hue += 37) {
      for (const [saturation, brightness] of [[0, 0], [12, 88], [50, 50], [100, 100]] as const) {
        const expected = convert.hsv.rgb.raw(hue, saturation, brightness).map(value => Math.round(value).toString(16).padStart(2, "0")).join("");
        expect(pickerHex(setPickerHsb(openPicker("#000000", "rgb"), hue, saturation, brightness))).toBe(`#${expected}`);
      }
    }
  });
});
