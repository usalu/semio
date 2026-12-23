/** 🔤️ The same name corpus read by the ECMAScript regular expression engine. */
import { expect, test } from "bun:test";
import law from "../🧫️fixtures/🔤️field-pattern/🔣️.json";

test("the field pattern accepts and refuses the shared names", () => {
  const pattern = new RegExp(law.pattern, "u");
  for (const name of law.accepted) expect([name, pattern.test(name)]).toEqual([name, true]);
  for (const name of law.refused) expect([name, pattern.test(name)]).toEqual([name, false]);
});
