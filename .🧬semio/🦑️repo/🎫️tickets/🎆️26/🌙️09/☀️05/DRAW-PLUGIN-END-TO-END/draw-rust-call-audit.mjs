import Parser from "web-tree-sitter";

await Parser.init();
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(".cache/b/d/m/j/6fdf5f5fded7e2654d30/node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));
const scope = "✏️s/🔌️plugins/🖍️draw";
const list = Bun.spawn(["repo","tools","exec","--light","git","--","-c","core.quotePath=false","diff","--name-only","--diff-filter=AM","--",scope], {stdout:"pipe"});
const output = await new Response(list.stdout).text();
if (await list.exited !== 0) throw new Error("Cannot list changed Draw Rust source");
const paths = [...new Set(output.split("\n").filter(line => line.startsWith(scope + "/") && line.endsWith(".rs")).concat(process.argv.slice(2)))];
function inspect(source, path) {
  const census = [];
  const tree = parser.parse(source);
  const definitions = new Map(tree.rootNode.namedChildren.filter(node => node.type === "function_item").map(node => [node.childForFieldName("name").text, []]));
  const calls = [];
  const nodes = [tree.rootNode];
  while (nodes.length) {
    const node = nodes.pop();
    if (node.type === "function_item") {
      const slots = definitions.get(node.childForFieldName("name")?.text);
      if (slots) slots.push(node.childForFieldName("parameters"));
    } else if (node.type === "call_expression") {
      const fn = node.childForFieldName("function");
      if (fn?.type === "identifier" && definitions.has(fn.text)) calls.push(node);
    }
    nodes.push(...node.namedChildren);
  }
  for (const call of calls) {
    const name = call.childForFieldName("function").text;
    const slots = definitions.get(name);
    if (slots.length !== 1 || !slots[0] || slots[0].namedChildren.some(node => node.type === "variadic_parameter")) continue;
    const actual = call.childForFieldName("arguments").namedChildren.filter(node => !node.type.endsWith("comment") && node.type !== "attribute_item").length;
    const expected = slots[0].namedChildren.filter(node => node.type === "parameter" || node.type === "self_parameter").length;
    if (actual !== expected) census.push({path, line: call.startPosition.row+1, name, actual, expected});
  }
  tree.delete();
  return census;
}
const probe = inspect("fn pair(one: u32, two: u32) {} fn caller() { pair(1); }", "probe");
if (probe.length !== 1 || probe[0].actual !== 1 || probe[0].expected !== 2) throw new Error("Arity audit failed its known mismatch");
const census = [];
for (const path of paths) census.push(...inspect(await Bun.file(path).text(), path));
for (const row of census) console.log(JSON.stringify(row));
console.log("Inspected " + paths.length + " changed Rust files. Candidate arity mismatches: " + census.length);
