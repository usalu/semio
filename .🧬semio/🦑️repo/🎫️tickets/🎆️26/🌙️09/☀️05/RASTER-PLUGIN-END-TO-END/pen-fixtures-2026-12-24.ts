/** 🧫️ Recomputes the expected values of the two pen fixtures from their hand-written inputs, with the TypeScript twin.
 * Run: `bun <this file> <pen module folder>`; review the diff before keeping it. */
const root = process.argv[2]!;
const kernel = await import(`${root}/〰️path/🟦️.ts`);
const tool = await import(`${root}/🛠️tool/🟦️.ts`);
const view = await import(`${root}/🛠️tool/🪟️overlay/🟦️.ts`);
const result = await import(`${root}/🛠️tool/📤️result/🟦️.ts`);
const pathFile = `${root}/〰️path/🧪️tests/🧫️fixtures/〰️path/🔣️.json`;
const toolFile = `${root}/🛠️tool/🧪️tests/🧫️fixtures/🛠️tool/🔣️.json`;
const paths = await Bun.file(pathFile).json();
for (const row of paths.flatten) row.expected = kernel.flatten(paths.paths[row.path], row.tolerance, row.budget);
for (const row of paths.polygon) row.expected = kernel.polygon(paths.paths[row.path], row.tolerance);
for (const row of paths.hit) row.expected = kernel.hit(paths.paths[row.path], row.at, row.radius, row.handles);
for (const row of paths.constrain) row.expected = kernel.constrain(row.from, row.to);
for (const row of paths.split) row.expected = kernel.split(row.cubic, row.t);
for (const row of paths.svg) row.expected = kernel.svgPath(paths.paths[row.path]);
for (const row of paths.edits) {
  const path = paths.paths[row.path];
  row.expected = row.op === "insert" ? kernel.insert(path, row.address, row.t) : row.op === "remove" ? kernel.remove(path, row.address) : row.op === "move" ? kernel.moveAnchor(path, row.address, row.delta)
    : row.op === "handle" ? kernel.setHandle(path, row.address, row.side, row.offset, row.broken) : row.op === "pull" ? kernel.pull(path, row.address, row.offset) : kernel.convert(path, row.address);
}
await Bun.write(pathFile, `${JSON.stringify(paths, null, 1)}\n`);
const tools = await Bun.file(toolFile).json();
for (const row of tools.scripts) {
  let state = tool.initialState(tools.context);
  const messages: unknown[] = [], handled: boolean[] = [], finishes: unknown[] = [], steps: unknown[] = [];
  for (const input of row.inputs) {
    const out = tool.reduce(state, tools.context, input);
    state = out.state;
    handled.push(out.handled);
    messages.push(...out.messages);
    if (out.finish) { finishes.push(out.finish); steps.push(result.steps(out.finish, row.options ?? tools.options)); }
  }
  const spoken = (locale: string) => messages.map(message => tool.text(locale, message));
  row.expected = { path: state.path, open: state.open, focus: state.focus, cursor: state.cursor, handled, messages, en: spoken("en"), de: spoken("de"), overlay: view.overlay(state, tools.context), finishes, steps };
}
await Bun.write(toolFile, `${JSON.stringify(tools, null, 1)}\n`);
