/** 🔮️ The third-party oracle of flow evaluation results: ajv validates every value on stdin against the declared output schema. */
import Ajv from "ajv/dist/2020";
import { join } from "node:path";

const schema = await Bun.file(join(import.meta.dir, "../../📤️result.json")).json();
const validate = new Ajv({ strict: false, allErrors: true }).compile(schema);
const values: unknown[] = await Bun.stdin.json();
const failures = values.filter((value) => !validate(value)).map((value) => `${new Ajv().errorsText(validate.errors)}: ${JSON.stringify(value)}`);
if (failures.length > 0) {
  console.error(failures.join("\n"));
  process.exit(1);
}
