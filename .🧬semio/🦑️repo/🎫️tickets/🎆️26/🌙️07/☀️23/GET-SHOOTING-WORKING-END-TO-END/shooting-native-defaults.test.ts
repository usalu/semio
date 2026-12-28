import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
import vectors from "./shooting-native-defaults.vectors.json";

const source = readFileSync("✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config/🚪️io/💾️binary/🦀️.rs", "utf8");

test("independent JSON defaults preserve authored Shooting values and overrides", () => {
  const ajv = new Ajv({ useDefaults: true });
  for (const {defaults, explicit} of Object.values(vectors)) {
    const properties = Object.fromEntries(Object.entries(defaults).map(([field, value]) => [
      field, { type: Array.isArray(value) ? "array" : typeof value, default: value },
    ]));
    const validate = ajv.compile({type: "object", properties, additionalProperties: false});
    for (const input of [{}, explicit]) {
      const expected = {...defaults, ...input};
      const model = structuredClone(input);
      expect(validate(model)).toBe(true);
      expect(model).toEqual(expected);
    }
  }
});

test("Shooting's Rust fields use bounded defaults with the same values", () => {
  for (const {defaults, helpers} of Object.values(vectors)) {
    for (const [field, value] of Object.entries(defaults)) {
      const helper = (helpers as Record<string, string>)[field];
      if (typeof value === "string") {
        expect(source).toContain(`#[value(default_text = "${value}")]\n    pub ${field}: String`);
        expect(source).toContain(`serde(default = "${helper}")`);
        expect(source).toContain(`pub fn ${helper}() -> String {\n    "${value}".into()\n}`);
        continue;
      }
      const body = source.match(new RegExp(`pub const fn ${helper}\\(\\) -> [^{]+\\{\\s*([^}]+)\\}`))?.[1].trim();
      expect(body).toBeDefined();
      expect(JSON.parse(body!)).toEqual(value);
      expect(source).toContain(`#[value(default = "${helper}")]`);
    }
  }
});
