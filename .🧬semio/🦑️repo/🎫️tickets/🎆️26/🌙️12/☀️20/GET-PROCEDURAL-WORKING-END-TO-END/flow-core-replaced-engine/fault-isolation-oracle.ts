import { expect, test } from "bun:test"
import { Graph, alg } from "graphlib"
import fixture from "../🧫️fixtures/🩹️fault-isolation.json"

type Node = { id: string; kind: string; value?: number; channel?: string; tree?: Tree }
type Tree = { nodes: Node[]; wires: string[][] }
type Fault = { message: string; source: string | null }
type Walk = { values: Record<string, number>; faults: Record<string, Fault>; pending: string[] }

function walk(tree: Tree, answer: number | undefined, seeds: Record<string, number>): Walk {
  const graph = new Graph()
  for (const node of tree.nodes) graph.setNode(node.id, node)
  for (const [from, , to] of tree.wires) graph.setEdge(from!, to!)
  const result: Walk = { values: {}, faults: {}, pending: [] }
  for (const id of alg.topsort(graph)) {
    const node = graph.node(id) as Node
    const wires = tree.wires.filter(wire => wire[2] === id)
    if (wires.some(wire => result.pending.includes(wire[0]!))) continue
    const failed = wires.find(wire => result.faults[wire[0]!] !== undefined)
    if (failed !== undefined) {
      const fault = result.faults[failed[0]!]!
      result.faults[id] = { message: fault.message, source: fault.source ?? failed[0]! }
      continue
    }
    const absent = wires.find(wire => wire[1] === "absent")
    if (absent !== undefined) {
      result.faults[id] = { message: `invalid input: missing channel ${absent[1]}`, source: null }
      continue
    }
    const port = (name: string) => result.values[wires.find(wire => wire[3] === name)?.[0] ?? ""] ?? 0
    if (node.kind === "input") result.values[id] = seeds[node.channel!]!
    else if (node.kind === "output") result.values[id] = result.values[wires[0]![0]!]!
    else if (node.kind === "law.number") result.values[id] = node.value!
    else if (node.kind === "law.sum") result.values[id] = port("a") + port("b")
    else if (node.kind === "law.fail") result.faults[id] = { message: "invalid input: refused", source: null }
    else if (node.kind === "law.remote") {
      if (answer === undefined) result.pending.push(id)
      else result.values[id] = answer
    } else {
      const inner = walk(node.tree!, answer, Object.fromEntries(wires.map(wire => [wire[3]!, result.values[wire[0]!]!])))
      const outputs = node.tree!.nodes.filter(inside => inside.kind === "output")
      const fault = outputs.map(output => inner.faults[output.id]).find(found => found !== undefined)
      if (inner.pending.length > 0) result.pending.push(id)
      else if (fault !== undefined) result.faults[id] = { message: fault.message, source: null }
      else result.values[id] = inner.values[outputs[0]!.id]!
    }
  }
  return result
}

test("the fault isolation fixture agrees with a graphlib walk", () => {
  for (const row of fixture.cases) {
    const actual = walk(row as unknown as Tree, (row.answers as Record<string, number>)["law.remote"], {})
    expect(actual, row.name).toEqual({ values: row.values, faults: row.faults, pending: row.pending } as unknown as Walk)
  }
})
