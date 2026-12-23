/** 💠️ The symbol reference graph: cycles, nesting depth, expanded size and definition order. */

/** 🪆️ The deepest instance nesting a drawing may hold. */
export const SYMBOL_DEPTH_MAXIMUM = 32;
/** 🧮️ The most nodes a drawing may hold once every instance is expanded. */
export const SYMBOL_EXPANDED_MAXIMUM = 100_000;

export type SymbolUse = { readonly id: string; readonly nodes: number; readonly instances: readonly string[] };
export type SymbolFault = "cycle" | "missing" | "depth" | "nodes";
export type SymbolAnalysis = { order: number[]; depth: number; expanded: number };

/** 🔎️ Walks every definition once, without recursion, and measures the layer tree `roots` against it. */
export function analyseSymbols(symbols: readonly SymbolUse[], roots: Omit<SymbolUse, "id">): SymbolAnalysis | { fault: SymbolFault } {
  const known = new Map(symbols.map((symbol, index) => [symbol.id, index]));
  const measured: ([number, number] | undefined)[] = new Array(symbols.length);
  const open = new Array<boolean>(symbols.length).fill(false);
  const order: number[] = [];
  const measure = (node: Omit<SymbolUse, "id">): [number, number] | SymbolFault => {
    let depth = 0, expanded = node.nodes;
    for (const id of node.instances) {
      const index = known.get(id);
      if (index === undefined) return "missing";
      const child = measured[index];
      if (!child) return "cycle";
      depth = Math.max(depth, child[0]);
      expanded = Math.min(expanded + child[1], Number.MAX_SAFE_INTEGER);
    }
    return [depth, expanded];
  };
  for (let start = 0; start < symbols.length; start++) {
    const stack: [number, number][] = [[start, 0]];
    while (stack.length > 0) {
      const [index, next] = stack.pop()!;
      if (measured[index]) continue;
      open[index] = true;
      const id = symbols[index]!.instances[next];
      if (id !== undefined) {
        const child = known.get(id);
        if (child === undefined) return { fault: "missing" };
        stack.push([index, next + 1]);
        if (!measured[child]) {
          if (open[child]) return { fault: "cycle" };
          stack.push([child, 0]);
        }
        continue;
      }
      const size = measure(symbols[index]!);
      if (typeof size === "string") return { fault: size };
      if (size[0] + 1 > SYMBOL_DEPTH_MAXIMUM) return { fault: "depth" };
      measured[index] = [size[0] + 1, size[1]];
      order.push(index);
    }
  }
  const size = measure(roots);
  if (typeof size === "string") return { fault: size };
  if (size[1] > SYMBOL_EXPANDED_MAXIMUM) return { fault: "nodes" };
  return { order, depth: size[0], expanded: size[1] };
}

/** 🔁️ Whether placing an instance of `target` inside the definition `container` would close a cycle. */
export function symbolWouldCycle(symbols: readonly SymbolUse[], container: string, target: string): boolean {
  const known = new Map(symbols.map(symbol => [symbol.id, symbol]));
  const seen = new Set<string>();
  const stack = [target];
  while (stack.length > 0) {
    const id = stack.pop()!;
    if (id === container) return true;
    if (seen.has(id)) continue;
    seen.add(id);
    for (const next of known.get(id)?.instances ?? []) stack.push(next);
  }
  return false;
}
