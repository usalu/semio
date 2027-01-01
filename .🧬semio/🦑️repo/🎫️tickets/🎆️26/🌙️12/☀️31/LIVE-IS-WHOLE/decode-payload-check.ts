/** 🔎️ Shows by running that live's decodePayload gives back a version 1 payload only with version and edges, and that the three texts of source-custody answer alike for what it lets through. Usage, from the checkout root: bun decode-payload-check.ts <text…> */
const { decodePayload } = await import(process.cwd() + "/🧰️framework/🔨️modules/🖱️ui/🎬️scene/📐️math/🧊️brep/🟦️.ts");
const line = { id: "a", curve: { kind: "line", origin: [0, 0, 0], direction: [1, 0, 0], range: [0, 1] } };
const bytes = (value: unknown) => new TextEncoder().encode(JSON.stringify(value));
const plain = decodePayload(bytes({ version: 1, edges: [line] }));
console.log("version 1, plain: keys", Object.keys(plain).join(","));
for (const extra of [{ box: [1, 1, 1] }, { polyhedron: {} }, { sphere: {} }, { cone: {} }, { torus: {} }, { cylinder: {} }, { note: "x" }]) {
  try { console.log("LET THROUGH", Object.keys(decodePayload(bytes({ version: 1, edges: [line], ...extra })))); } catch (error) { console.log("refused with", Object.keys(extra)[0], "|", (error as Error).message); }
}
const two = { version: 2 as const, edges: [line], box: [1, 1, 1] };
for (const file of process.argv.slice(2)) {
  const { sourceDisplayPayload } = await import(file);
  console.log(file.split("/").pop(), JSON.stringify(sourceDisplayPayload(plain)) === JSON.stringify({ version: 1, edges: plain.edges }), JSON.stringify(sourceDisplayPayload(two)) === JSON.stringify({ version: 2, edges: two.edges }));
}
