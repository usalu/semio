/** 🔮️ The shared cases a second way, over parsed values: what copies call, and which ports and wires a call keeps. */
import { expect, test } from "bun:test"
import fixture from "./🧫️fixtures/🔣️.json"

type Neuron = { readonly id: string; readonly kind: string; readonly params: Record<string, string>; readonly tree?: Tree }
type Tree = { readonly neurons: readonly Neuron[] }
type Node = { readonly id: string; readonly kind: string; readonly params: Record<string, string | undefined> }
type Edge = { readonly id: string; readonly from: readonly string[]; readonly to: readonly string[] }

const treeOf = (node: Node): Tree => (node.kind === "cluster" ? JSON.parse(node.params.tree!) : { neurons: [] })
const functionsIn = (tree: Tree): string[] => tree.neurons.flatMap((neuron) => (neuron.tree ? [neuron.id, ...functionsIn(neuron.tree)] : []))
const callsIn = (tree: Tree): string[] => tree.neurons.flatMap((neuron) => [...(neuron.kind === "call" ? [neuron.params.function!] : []), ...(neuron.tree ? callsIn(neuron.tree) : [])])
const held = (node: Node): { function?: string; mode?: string } => JSON.parse(node.params.params ?? "{}")

test.each(fixture.pastes.map((row) => [row.name, row] as const))("%s", (_, row) => {
  const document = row.document as readonly Node[]
  const copied = row.copied.map((id) => document.find((node) => node.id === id)!)
  const renamed = new Set(copied.flatMap((node) => [node.id, ...functionsIn(treeOf(node))]))
  const copy = (id: string) => (renamed.has(id) ? `${id}'` : id)
  const copies = Object.fromEntries(copied.map((node) => [node.id, { functions: functionsIn(treeOf(node)).map(copy), calls: (node.kind === "cluster" ? callsIn(treeOf(node)) : [held(node).function!]).map(copy) }]))
  expect(copies).toEqual(row.copies as never)
})

/** 🔌️ The ports of the function node over `tree` in `mode`. */
const ports = (tree: Tree, mode: string) => {
  const channels = (kind: string) => tree.neurons.filter((neuron) => neuron.kind === kind).map((neuron) => neuron.params.channel!)
  const inputs = channels("input")
  const outputs = channels("output")
  const lead: Record<string, [string[], string[], string[]]> = { filter: [["items"], ["items", "item", "index"], ["kept", "rejected"]], fold: [["state", "items"], ["items", "state", "item", "index"], ["state", "history"]] }
  const [first, hidden, produced] = lead[mode] ?? [[], [], mode === "repeat" ? outputs.filter((name) => name !== "again") : outputs]
  return { inputs: [...first, ...inputs.filter((name) => !hidden.includes(name)), "when", "otherwise"], outputs: produced }
}

const kept = (edges: readonly Edge[], node: string, found: ReturnType<typeof ports>) => edges.filter((edge) => !(edge.to[0] === node && !found.inputs.includes(edge.to[1]!)) && !(edge.from[0] === node && !found.outputs.includes(edge.from[1]!))).map((edge) => edge.id)

const functionOf = (document: readonly Node[], id: string | undefined) => document.find((node) => node.kind === "cluster" && node.id === id)

test.each(fixture.modes.map((row) => [row.name, row] as const))("%s", (_, row) => {
  const document = row.document as readonly Node[]
  const node = document.find((entry) => entry.id === row.node)!
  const found = ports(treeOf(node.kind === "cluster" ? node : functionOf(document, held(node).function)!), row.mode)
  expect(found).toEqual({ inputs: row.inputs, outputs: row.outputs })
  expect(kept(row.edges as never, row.node, found)).toEqual(row.kept)
})

test.each(fixture.switches.map((row) => [row.name, row] as const))("%s", (_, row) => {
  const document = row.document as readonly Node[]
  const node = document.find((entry) => entry.id === row.node)!
  const target = functionOf(document, row.function)
  expect(held(node).function === undefined || !target).toBe("refused" in row)
  if (!target || "refused" in row) return
  const found = ports(treeOf(target), held(node).mode!)
  expect(found).toEqual({ inputs: row.inputs!, outputs: row.outputs! })
  expect(kept(row.edges as never, row.node, found)).toEqual(row.kept!)
})

test.each(fixture.calls.map((row) => [row.name, row] as const))("%s", (_, row) => {
  const document = row.document as readonly Node[]
  const target = functionOf(document, row.function)
  expect(!target).toBe("refused" in row)
  if (!target) return
  const free = Array.from({ length: document.length + 1 }, (_, at) => `call_${at + 1}`).find((id) => document.every((node) => node.id !== id))
  expect({ id: free, ...ports(treeOf(target), "once") }).toEqual({ id: row.id!, inputs: row.inputs!, outputs: row.outputs! })
})

test.each(fixture.contracts.map((row) => [row.name, row] as const))("%s", (_, row) => {
  const document = row.document as readonly Node[]
  const node = document.find((entry) => entry.id === row.node)!
  const target = functionOf(document, held(node).function)
  const found = target ? ports(treeOf(target), held(node).mode!) : { inputs: JSON.parse(node.params.inputPorts!), outputs: JSON.parse(node.params.outputPorts!) }
  expect({ title: target?.params.name ?? null, ...found }).toEqual({ title: row.title, inputs: row.inputs, outputs: row.outputs })
})
