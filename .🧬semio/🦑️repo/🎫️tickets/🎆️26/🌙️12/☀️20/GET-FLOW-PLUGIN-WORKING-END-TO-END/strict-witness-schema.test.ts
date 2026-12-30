import Ajv from "ajv";
import { expect, test } from "bun:test";

test("strict archive witness fixture follows its authored schema", async () => {
  const pattern = "*framework/*products/*os/*modules/*plugin/*instance/*docs/*envelope/*staging/*envelope-jobs/strict-witness.schema.json";
  const paths = Array.from(new Bun.Glob(pattern).scanSync("."));
  expect(paths).toHaveLength(1);
  const schema = await Bun.file(paths[0]).json();
  const data = await Bun.file(paths[0].replace(".schema.json", ".json")).json();
  const validate = new Ajv().compile(schema);
  expect(validate(data), JSON.stringify(validate.errors)).toBe(true);
});
