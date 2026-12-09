// Records bun's JSON.parse outcome (value or error message) for a fixed list of inputs. Usage: bun workspace-port-c-catalog-json-oracle.ts <out.json>
import { writeFileSync } from "node:fs";
const inputs: string[] = [
  "", " ", "{", "}", "[", "]", "{}", "[]", "null", "true", "false", "nul", "tru", "fals", "01", "-", "-0", "1.", "1e", "1e+", ".5", "+1", "1.5e3", "0.0", "123456789012345678901234567890",
  "\"", "\"a", "\"a\"", "\"\\x\"", "\"\\u12\"", "\"\\u12G4\"", "\"\\", "\"a\nb\"", "\"a\tb\"", "'a'", "{\"a\":1,}", "[1,]", "[1 2]", "{\"a\" 1}", "{\"a\":}", "{a:1}", "{\"a\":1 \"b\":2}", "{1:2}",
  "[1,2", "{\"a\":1", "{\"a\":[}", "[}", "{]", "1 2", "{} {}", "nulll", "NaN", "Infinity", "undefined", "// c\n{}", "/* c */ {}", "\u00a0{}", "\ufeff{}", "{\"a\":1}x", "[1,2,3]x", "\"\\ud800\"", "\"\\u00e9\"",
  "{\"__proto__\":1}", "{\"a\":1,\"a\":2}", "{\"b\":1,\"a\":2,\"10\":3,\"2\":4}", "[[[[1]]]]", "{\"a\":{\"b\":[1,{\"c\":null}]}}", "\t\n\r {\"a\" : 1 }", "\"\\/\\b\\f\\n\\r\\t\\\"\\\\\"", "\u2028", "[\u2028]", "-1", "1E5", "0e0", "-0.0", "1e400",
];
const rows = inputs.map((input) => {
  try { const value = JSON.parse(input); return { input, ok: true, value: JSON.stringify(value) ?? null }; }
  catch (error) { return { input, ok: false, message: (error as Error).message }; }
});
writeFileSync(process.argv[2]!, JSON.stringify({ version: 1, generatedBy: "workspace-port-c-catalog-json-oracle.ts (bun JSON.parse)", rows }, null, 2) + "\n");
console.log(rows.length);
