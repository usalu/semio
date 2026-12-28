import { readFile, realpath } from "node:fs/promises";
import { createHash } from "node:crypto";
import { dirname, resolve } from "node:path";
import ts from "typescript";
import Ajv from "ajv";

const root = process.cwd();
const { validateJsonSchemaSubset } = await import(resolve(root, "🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts"));
const owner = "✏️s/🧑‍💻dev/🎭️variants/📕️stdio-xlsx";
const declaration = JSON.parse(await readFile(resolve(root, owner, "🧬️schema/🔣️.json"), "utf8"));
const schema = JSON.parse(await readFile(resolve(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧩️contribution/🧬️schema/🔣️.json"), "utf8"));
const contract = { ...schema.properties.releaseViteConfig, $defs: schema.$defs };
const ours = validateJsonSchemaSubset(contract, declaration.releaseViteConfig);
const ajv = new Ajv({ strict: false });
const valid = ajv.validate(contract, declaration.releaseViteConfig);
if (ours.length || !valid) throw Error(JSON.stringify({ ours, ajv: ajv.errors }));
const file = resolve(root, declaration.releaseViteConfig);
const bytes = await readFile(file);
if (createHash("sha256").update(bytes).digest("hex") !== "a42fa7e056e65507fc2aeb3a2ae7f849e91255ecaa7bfd96fbfb13d71ba498a6") throw Error("Release entry digest mismatch");
const source = ts.createSourceFile(file, bytes.toString("utf8"), ts.ScriptTarget.Latest, true, ts.ScriptKind.TS);
if (source.parseDiagnostics.length) throw Error("Release entry has syntax errors");
let imports = 0;
for (const statement of source.statements) if (ts.isImportDeclaration(statement) && ts.isStringLiteral(statement.moduleSpecifier)) {
 const specifier = statement.moduleSpecifier.text;
 if (!specifier.startsWith(".")) throw Error("Unexpected nonrelative import");
 const dependency = await realpath(resolve(dirname(file), specifier));
 const imported = ts.createSourceFile(dependency, await readFile(dependency, "utf8"), ts.ScriptTarget.Latest, true, ts.ScriptKind.TS);
 if (imported.parseDiagnostics.length) throw Error("Imported source has syntax errors");
 const exported = imported.statements.some(statement => ts.isFunctionDeclaration(statement) && statement.name?.text === "createFrameworkOsDevConfig" || ts.isFunctionDeclaration(statement) && statement.name?.text === "createXlsxViteConfig");
 if (!exported) throw Error("Expected imported function not declared");
 imports++;
}
if (imports !== 2) throw Error("Expected two imports");
console.log(JSON.stringify({ digest: "a42fa7e056e65507fc2aeb3a2ae7f849e91255ecaa7bfd96fbfb13d71ba498a6", imports, schema: "repo and Ajv passed" }));
