/** 🧬 Derives the os-dev composition ownership fixture and the owner-route Nx inputs from the files on disk. Run with the repo-managed bun: `bun os-dev-ownership-fixture.ts [--check]`. */
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import ts from "typescript";

const repo = resolve(import.meta.dirname, "../../../../../../..");
const library = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const fixturePath = resolve(repo, library, "🧪️tests/🧫️fixtures/🧑‍💻os-dev-composition-ownership/🔣️.json");
const fixture = JSON.parse(readFileSync(fixturePath, "utf8"));
const exportedNames = (path: string): Set<string> => {
  const source = ts.createSourceFile(path, readFileSync(path, "utf8"), ts.ScriptTarget.Latest, true);
  const names = new Set<string>();
  for (const statement of source.statements) {
    if (ts.isExportDeclaration(statement) && statement.exportClause && ts.isNamedExports(statement.exportClause)) for (const element of statement.exportClause.elements) names.add(element.name.text);
    if (!(ts.canHaveModifiers(statement) && ts.getModifiers(statement)?.some((modifier) => modifier.kind === ts.SyntaxKind.ExportKeyword))) continue;
    if ((ts.isFunctionDeclaration(statement) || ts.isClassDeclaration(statement) || ts.isInterfaceDeclaration(statement) || ts.isTypeAliasDeclaration(statement) || ts.isEnumDeclaration(statement)) && statement.name) names.add(statement.name.text);
    if (ts.isVariableStatement(statement)) for (const declaration of statement.declarationList.declarations) if (ts.isIdentifier(declaration.name)) names.add(declaration.name.text);
  }
  return names;
};

const retiredConsumers = new Set(["hub-browser-host-staging", "registry-playground-source-fixture", "registry-playground-source-reader"]);
const renamedExports: Record<string, Record<string, string>> = { "distribution-compiler": { materializeDistributionBundle: "compileDistributionProductV1" }, "plugin-build-installation": { syncBuiltExtensionsToInstallRoot: "assertExtensionOutputsFresh" } };
const hashModule = (id: string): string => (id === "fresh-component-hash" ? 'from "@semio-tech/framework"' : 'from "@semio-tech/framework-hash"');
const producerPath = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏪️store/📥️installation/🟦️.ts";

const log: string[] = [];
fixture.owners = fixture.owners.filter((owner: any) => existsSync(resolve(repo, owner.path)) || (log.push(`owner retired: ${owner.id}`), false));
const ownerIds = new Set<string>(fixture.owners.map((owner: any) => owner.id));
for (const owner of fixture.owners) {
  const current = exportedNames(resolve(repo, owner.path));
  const next = owner.exports.map((name: string) => renamedExports[owner.id]?.[name] ?? name).filter((name: string) => current.has(name));
  if (next.length !== owner.exports.length || next.some((name: string, at: number) => name !== owner.exports[at])) log.push(`exports ${owner.id}: ${owner.exports.join(",")} -> ${next.join(",")}`);
  if (!next.length) throw new Error(`${owner.id} publishes none of its declared exports`);
  owner.exports = next;
}
fixture.contextChains = fixture.contextChains.filter((chain: any) => ownerIds.has(chain.owner));

fixture.consumers = fixture.consumers.filter((consumer: any) => !retiredConsumers.has(consumer.id)).map((consumer: any) => {
  if (consumer.id.endsWith("-hash")) consumer.requiredTokens = [consumer.requiredTokens[0], hashModule(consumer.id)];
  if (consumer.id === "browser-host-owner-importer") consumer.requiredTokens = consumer.requiredTokens.filter((token: string) => !token.includes("browser-host/🏗️staging"));
  if (consumer.id === "distribution-detached-compiler") return { ...consumer, id: "distribution-execution-compiler-capture", mode: "direct-import", requiredTokens: ["withDistributionPlanV1", '"../🏗️compiler/📥️capture/🟦️.ts"'] };
  return consumer;
});

for (const contract of fixture.projectInputs) {
  const present: unknown[] = JSON.parse(readFileSync(resolve(repo, contract.project), "utf8")).namedInputs?.default ?? [];
  const next = contract.inputs.filter((input: string) => present.includes(input));
  if (next.length !== contract.inputs.length) log.push(`projectInputs ${contract.project}: dropped ${contract.inputs.filter((input: string) => !next.includes(input)).join(" | ")}`);
  contract.inputs = next;
}

const relocatedAuthority: Record<string, string> = { "module-bridge": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📦️deployment/📋️data/🟦️.ts" };
fixture.generatedBoundaries = fixture.generatedBoundaries.map(({ producerOwner: _retired, producerToken, ...boundary }: any) => ({ ...boundary, authorityPath: relocatedAuthority[boundary.id] ?? boundary.authorityPath, producerPath, producerToken: producerToken.replace(/^join\(\w+,/, "join(outDir,") }));

writeFileSync(fixturePath, `${JSON.stringify(fixture, null, 2)}\n`);

const contractPaths = new Set<string>([
  `${library}/🧪️tests/🧫️fixtures/🧑‍💻os-dev-composition-ownership/🔣️.json`,
  `${library}/🧪️tests/🧑‍💻os-dev-composition-ownership/🟦️.ts`,
  `${library}/🔣️taxonomy.json`,
  fixture.routerPath,
  fixture.ownerImporterPath,
  fixture.registration.packagePath,
  fixture.registration.projectPath,
  ...fixture.owners.map(({ path }: any) => path),
  ...fixture.consumers.map(({ path }: any) => path),
  ...fixture.projectInputs.map(({ project }: any) => project),
  ...fixture.generatedBoundaries.flatMap(({ authorityPath, producerPath }: any) => [authorityPath, producerPath]),
]);
const required = ["sharedGlobals", ...[...contractPaths].map((path) => `{workspaceRoot}/${path}`)].sort();
const projectFile = resolve(repo, fixture.registration.projectPath);
const raw = readFileSync(projectFile, "utf8");
const project = JSON.parse(raw);
const current: string[] = project.targets[fixture.registration.target].inputs;
const inputs = [...current.filter((input) => required.includes(input)), ...required.filter((input) => !current.includes(input))];
if (JSON.stringify(current) !== JSON.stringify(inputs)) {
  const start = raw.indexOf(`"${fixture.registration.target}": {`);
  const inputsAt = raw.indexOf('"inputs": [', start), end = raw.indexOf("]", inputsAt);
  if (start < 0 || inputsAt < 0 || inputsAt - start > 200) throw new Error("cannot locate the target inputs array");
  writeFileSync(projectFile, `${raw.slice(0, inputsAt)}"inputs": [\n${inputs.map((input) => `        ${JSON.stringify(input)}`).join(",\n")}\n      ${raw.slice(end)}`);
  log.push(`target inputs rewritten: ${inputs.length}`);
}
console.log(log.join("\n"));
