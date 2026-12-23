/** 🔮️ Words the shared faults with a second implementation and finds every code the engine declares in the table. */
import { expect, test } from "bun:test"
import { readFileSync } from "node:fs"
import words from "../🔣️.json"
import fixture from "./🧫️fixtures/🔣️.json"

type Fault = Record<string, unknown>
const table = words.codes as Record<string, Record<string, string>>
const sentence = (fault: Fault, locale: string): string => {
  if (typeof fault.code !== "string") return String(fault.text)
  const template = (table[fault.code] ?? (words.unknown as Record<string, string>))[locale]!
  return template.replace(/\{(\w+)\}/g, (_, name: string) => (name === "cause" ? sentence(fault.cause as Fault, locale) : String(fault[name] ?? "")))
}

test.each(fixture.cases.map((row) => [row.id, row] as const))("%s", (_, row) => {
  expect(sentence(row.fault as Fault, "en")).toBe(row.en)
  expect(sentence(row.fault as Fault, "de")).toBe(row.de)
})

test("every code of the engine has English and German words", () => {
  const engine = readFileSync(new URL("../../../../🧠️neural/⚙️engine/⏱️evaluation/🧩️function/🦀️.rs", import.meta.url), "utf8")
  const declared = [...engine.match(/FAULT_CODES: \[&str; \d+\] = \[([^\]]*)\]/)![1]!.matchAll(/"(\w+)"/g)].map((found) => found[1]!)
  expect(Object.keys(table).sort()).toEqual([...declared].sort())
  for (const entry of [...Object.values(table), words.unknown as Record<string, string>]) for (const locale of ["en", "de"]) expect(entry[locale]).toBeTruthy()
  for (const code of engine.matchAll(/\bfault\("(\w+)"/g)) expect(declared).toContain(code[1]!)
})
