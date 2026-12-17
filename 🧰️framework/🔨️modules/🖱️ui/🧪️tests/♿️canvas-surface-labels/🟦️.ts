import { expect, test } from "bun:test";
import { contentHostsDe, contentHostsEn } from "../../🌐️i18n/🧩️content-hosts/🟦️.ts";
import law from "../🧫️fixtures/♿️canvas-surface/🔣️.json" with { type: "json" };

test("the canvas surface carries a localized accessible name in en and de", () => {
  const name = law.key.split(".").at(-1) as keyof typeof contentHostsEn.host;
  expect(contentHostsEn.host[name].label.normal).toBe(law.labels.en);
  expect(contentHostsDe.host[name].label.normal).toBe(law.labels.de);
});
