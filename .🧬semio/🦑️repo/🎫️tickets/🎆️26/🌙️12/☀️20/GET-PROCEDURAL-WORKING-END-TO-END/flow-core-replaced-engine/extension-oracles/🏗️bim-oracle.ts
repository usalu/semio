import { expect, test } from "bun:test"
import { mapValues, partition, sortBy } from "lodash-es"
import fixture from "../🧫️fixtures/🧮️operators/🔣️.json"

type Json = null | boolean | number | string | { [key: string]: Json }
type Entry = { [key: string]: Json }
type Case = { id: string; operator: string; input: Entry; output?: Json; error?: string }

function run(operator: string, input: Entry): Entry {
  const list = (items: Json[]): Entry => ({ $schema: "list", ...Object.fromEntries(items.map((item, index) => [String(index), item])) })
  const ordered = (entry: Json): Entry[] => sortBy(Object.keys(entry as Entry), Number).map(key => (entry as Entry)[key] as Entry)
  const value = (key: string) => (input[key] as Entry).value as number
  const positive = (...keys: string[]) => {
    for (const key of keys) if (!(value(key) > 0)) throw new Error(`${key} must be a positive number`)
    return mapValues(input, entry => (entry as Entry).value!)
  }
  switch (operator) {
    case "bim.assemble.story": {
      const [spaces, elements] = partition(ordered(input.elements!), item => item.$schema === "space")
      return { story: { $schema: "story", elevation: 0, height: 3, elements: list(elements), spaces: list(spaces) } }
    }
    case "bim.assemble.building": return { building: { $schema: "building", name: "Building", stories: list(ordered(input.stories!)) } }
    case "bim.element.wall": return { wall: { $schema: "wall", ...positive("length", "height", "thickness") } }
    case "bim.element.slab": return { slab: { $schema: "slab", ...positive("width", "depth", "thickness") } }
    case "bim.element.window": {
      if (!(value("sill") >= 0)) throw new Error("sill must not be negative")
      return { window: { $schema: "window", ...positive("width", "height") } }
    }
    default: throw new Error(`No independent oracle for ${operator}`)
  }
}

test("the bim operator fixture agrees with lodash", () => {
  for (const row of fixture.cases as unknown as Case[]) {
    if (row.error === undefined) expect(run(row.operator, row.input), row.id).toEqual(row.output as Entry)
    else expect(() => run(row.operator, row.input), row.id).toThrow(row.error)
  }
})
