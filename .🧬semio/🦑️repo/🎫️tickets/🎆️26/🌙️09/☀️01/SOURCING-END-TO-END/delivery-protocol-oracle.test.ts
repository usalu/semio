import { expect, test } from "bun:test";
import Ajv from "ajv";
import { join } from "node:path";

const directory = join(process.cwd(), "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️owned-growth/🔌️delivery");

test("the delivery protocol accepts the Rust constants and rejects altered values", async () => {
  const [schema, rust] = await Promise.all([
    Bun.file(join(directory, "🧬️schema/🔣️.json")).json(),
    Bun.file(join(directory, "🦀️.rs")).text(),
  ]);
  const validate = new Ajv().compile(schema.definitions.Protocol);
  const protocol = {
    argument: rust.match(/const ARGUMENT: &str = "([^"]+)"/)?.[1],
    marker: rust.match(/const MARKER: &str = "([^"]+)"/)?.[1],
    maximumBytes: Number(rust.match(/const MAXIMUM_BYTES: usize = (\d+)/)?.[1]),
    deadlineMilliseconds: Number(rust.match(/const DEADLINE_MILLISECONDS: u64 = (\d+)/)?.[1]),
  };
  expect(validate(protocol)).toBe(true);
  for (const key of Object.keys(protocol)) expect(validate({ ...protocol, [key]: null })).toBe(false);
});
