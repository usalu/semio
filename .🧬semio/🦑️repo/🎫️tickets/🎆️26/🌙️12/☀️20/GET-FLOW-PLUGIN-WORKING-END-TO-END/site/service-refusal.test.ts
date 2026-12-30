import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import Ajv from "ajv";
import cases from "./service-refusal.json";
import schema from "./service-refusal.schema.json";

const { serviceRefusalTextV1 } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🛫️spawned-session/🟢️request-service-operation/🗣️refusal/🟦️.ts")).href);

test("service refusals match the bilingual registry and SQLite lookup", () => {
  expect(new Ajv().validate(schema, cases)).toBe(true);
  using db = new Database(":memory:");
  db.exec("CREATE TABLE refusal(reason TEXT PRIMARY KEY, en TEXT NOT NULL, de TEXT NOT NULL)");
  const insert = db.query("INSERT INTO refusal VALUES (?, ?, ?)");
  const lookup = db.query("SELECT CASE lower(substr(?, 1, 2)) WHEN 'en' THEN en WHEN 'de' THEN de ELSE en || ' | ' || de END AS text FROM refusal WHERE reason = ?");
  for (const { reason, en, de } of cases) insert.run(reason, en, de);
  for (const { reason } of cases) {
    for (const locale of ["en", "en-US", "de", "DE_de", "fr", ""]) {
      expect(serviceRefusalTextV1(new Error(reason), locale)).toBe(lookup.get(locale, reason)?.text);
    }
  }
});

test("cancelled, unexpected and prototype-like inputs remain diagnostics", () => {
  for (const input of [
    new Error("inference-opening: owner retired"),
    new Error("inference-proposal: epoch exhausted"),
    new Error("inference.denied: extra diagnostic"),
    new Error("constructor"),
    new Error("__proto__"),
    "inference.denied",
    { message: "inference.denied" },
    null,
  ]) expect(serviceRefusalTextV1(input, "en")).toBeNull();
});
