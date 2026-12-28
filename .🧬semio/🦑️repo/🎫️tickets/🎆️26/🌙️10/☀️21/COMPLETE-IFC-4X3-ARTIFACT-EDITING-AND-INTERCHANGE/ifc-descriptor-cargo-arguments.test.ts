import { expect, test } from "bun:test";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import Ajv from "ajv";
import vector from "./ifc-descriptor-cargo-arguments.json";

const { descriptorEmitterCargoArgumentsV1 } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️packages/🦀️rust/🖨️describe/🛠️emitter/📋️contract/cargo.ts")).href);
const validProfile = new Ajv().compile({ enum: vector.profiles });

test("the descriptor emitter compiler selector is available without the artifact registry", () => {
  for (const profile of vector.profiles) {
    expect(validProfile(profile)).toBe(true);
    const selector = descriptorEmitterCargoArgumentsV1(profile);
    expect(selector).toEqual(vector.selectors.map(value => value === "<profile>" ? profile : value));
    expect(Object.isFrozen(selector)).toBe(true);
  }
  for (const profile of vector.invalid) {
    expect(validProfile(profile)).toBe(false);
    expect(() => descriptorEmitterCargoArgumentsV1(profile)).toThrow();
  }
});
