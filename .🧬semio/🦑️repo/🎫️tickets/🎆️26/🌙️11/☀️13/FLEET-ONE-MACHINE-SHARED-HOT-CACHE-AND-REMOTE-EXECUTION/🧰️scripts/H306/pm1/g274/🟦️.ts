import { expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import picomatch from "picomatch";
import ts from "typescript";
import { artifactFacetPathIsDeclared } from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔍️discovery/🪪️mutation-owner-identity/🟦️.ts";
import { loadCatalogTaxonomy } from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔍️discovery/🔐️taxonomy-authority/🟦️.ts";
import { newScaffoldIoTree, newScaffoldSubsetTree } from "../g254/🟦️.ts";
import { artifactIoArchitectureBreaches, missingArtifactDiffWireTypes, semanticArtifactIoItems, schemaTypeScriptWireSymbols, schemaRustWireDependencies } from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🚪️io/🏛️architecture/🟦️.ts";
import Parser from "web-tree-sitter";
import type { ArtifactScaffoldLeaf } from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️builder/🟦️.ts";

const library = resolve(import.meta.dir, "../..");
const vector = JSON.parse(readFileSync(join(library, "🧪️tests/🧫️fixtures/🚪️artifact-io-ownership/🔣️.json"), "utf8")) as { accepted: string[]; rejected: string[] };
const taxonomy = loadCatalogTaxonomy();

test("native codec implementations belong to their declared physical representation", async () => {
  const fixture = JSON.parse(readFileSync(join(library, "🧪️tests/🧫️fixtures/🚪️artifact-native-representations/🔣️.json"), "utf8")) as { cases: {representation: string; source: string; misplaced: string[]}[] };
  const output = process.env.SEMIO_TEST_ARTIFACT_DIR;
  if (!output) throw Error("SEMIO_TEST_ARTIFACT_DIR must name caller-owned ticket output");
  mkdirSync(output, {recursive:true});
  const root = mkdtempSync(join(output,"native-representation-"));
  await Parser.init();
  const parser = new Parser();
  parser.setLanguage(await Parser.Language.load(join(dirname(Bun.resolveSync("tree-sitter-wasms/package.json",library)),"out/tree-sitter-rust.wasm")));
  const owners = new Map([["ArtifactDsl","📝️text"],["OpText","📝️text"],["DiffText","📝️text"],["diff_text","📝️text"],["ArtifactPack","💾️binary"],["OpBinary","💾️binary"],["DiffBinary","💾️binary"],["diff_binary","💾️binary"],["ArtifactSqliteSnapshot","🪶️sqlite"]]);
  try {
    for (const row of fixture.cases) {
      const tree = parser.parse(row.source)!;
      expect(tree.rootNode.hasError()).toBe(false);
      const misplaced = new Set<string>();
      const visit = (node: Parser.SyntaxNode): void => {
        const name = (node.type === "impl_item" ? node.childForFieldName("trait") : node.type === "macro_invocation" ? node.childForFieldName("macro") : null)?.text.replace(/\s/gu,"").split("::").at(-1);
        if (name && owners.has(name) && owners.get(name) !== row.representation) misplaced.add(name);
        for (const child of node.namedChildren) visit(child);
      };
      visit(tree.rootNode); tree.delete();
      expect([...misplaced].sort()).toEqual(row.misplaced);
      const directory = join(root,"artifact/🚪️io",row.representation,"🧬️mutations");
      mkdirSync(directory,{recursive:true}); writeFileSync(join(directory,"🦀️.rs"),row.source);
      const found = artifactIoArchitectureBreaches(root,["artifact"],taxonomy).filter(breach => breach.scope.endsWith(row.representation+"/🧬️mutations/🦀️.rs") && breach.kind === "artifact-io/representation-codec");
      expect(found.length).toBe(row.misplaced.length ? 1 : 0);
      if (found[0]) for (const name of row.misplaced) expect(found[0].reason).toContain(name);
      rmSync(join(root,"artifact"),{recursive:true,force:true});
    }
  } finally {parser.delete();rmSync(root,{recursive:true,force:true});}
});

test("native codecs exclude host document-store and publication authority",async()=>{
 const fixture=JSON.parse(readFileSync(join(library,"🧪️tests/🧫️fixtures/🚪️artifact-io-host-owners/🔣️.json"),"utf8")) as {cases:{source:string;host:string[]}[]};
 const output=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!output)throw Error("SEMIO_TEST_ARTIFACT_DIR must name caller-owned ticket output");
 mkdirSync(output,{recursive:true});const root=mkdtempSync(join(output,"native-host-"));
 await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(join(dirname(Bun.resolveSync("tree-sitter-wasms/package.json",library)),"out/tree-sitter-rust.wasm")));
 try{for(const row of fixture.cases){
  const tree=parser.parse(row.source)!;expect(tree.rootNode.hasError()).toBe(false);const names=new Set<string>();
  const walk=(node:Parser.SyntaxNode):void=>{if(["identifier","type_identifier"].includes(node.type)&&/^(?:ArtifactStore|DocumentStoreOwners|ArtifactEnvelope(?:Snapshot|Mutation|Vcs)FieldAuthority|\w*(?:PublicationLease|ProjectionAdoptionTarget))$/u.test(node.text))names.add(node.text);if(!["string_literal","raw_string_literal","line_comment","block_comment"].includes(node.type))for(const child of node.namedChildren)walk(child);};walk(tree.rootNode);tree.delete();
  expect([...names].sort()).toEqual(row.host);
  const directory=join(root,"artifact/🚪️io/💾️binary/🧬️mutations");mkdirSync(directory,{recursive:true});writeFileSync(join(directory,"🦀️.rs"),row.source);
  const found=artifactIoArchitectureBreaches(root,["artifact"],taxonomy).filter(breach=>breach.kind==="artifact-io/io-host-authority");
  expect(found.length).toBe(row.host.length?1:0);if(found[0])for(const name of row.host)expect(found[0].reason).toContain(name);
  rmSync(join(root,"artifact"),{recursive:true,force:true});
 }}finally{parser.delete();rmSync(root,{recursive:true,force:true});}
});

test("framework products with paired snapshot schema and IO are architecture owners", () => {
  const fixture = JSON.parse(readFileSync(join(library, "🧪️tests/🧫️fixtures/🚪️artifact-io-framework-owner-roots/🔣️.json"), "utf8")) as {owners: {path: string; schema: boolean; io: boolean; snapshot: boolean; checked: boolean}[]; semanticSource: string; physicalSource: string};
  const output = process.env.SEMIO_TEST_ARTIFACT_DIR;
  if (!output) throw Error("SEMIO_TEST_ARTIFACT_DIR must name caller-owned ticket output");
  mkdirSync(output, {recursive:true});
  const root = mkdtempSync(join(output, "framework-owner-discovery-"));
  const ignored = picomatch("**/{🧪️tests,🧫️fixtures,📚️examples,📦️packages,🔮️oracles}/**");
  try {
    for (const owner of fixture.owners) {
      expect(!ignored(owner.path) && (owner.path.includes("/🗿️artifacts/") || owner.schema && owner.snapshot && owner.io)).toBe(owner.checked);
      if (owner.schema) {
        const dir = join(root, owner.path, "🧬️schema", owner.snapshot ? "📸️snapshot" : "💡️inferences");
        mkdirSync(dir, {recursive:true}); writeFileSync(join(dir,"🦀️.rs"),fixture.semanticSource);
      }
      if (owner.io) {
        const dir = join(root,owner.path,"🚪️io/📝️text/📸️snapshot");
        mkdirSync(dir,{recursive:true}); writeFileSync(join(dir,"🦀️.rs"),fixture.physicalSource);
      }
    }
    const expected = fixture.owners.filter(owner => owner.checked).map(owner => `${owner.path}/🧬️schema/📸️snapshot/🦀️.rs`).sort();
    expect(artifactIoArchitectureBreaches(root,undefined,taxonomy).filter(row => row.kind === "artifact-io/schema-codec").map(row => row.scope).sort()).toEqual(expected);
  } finally {rmSync(root,{recursive:true,force:true});}
});

test("semantic and physical source declarations remain in separate owners", async () => {
  const rows = JSON.parse(readFileSync(join(library, "🧪️tests/🧫️fixtures/🚪️artifact-io-source-boundary/🔣️.json"), "utf8")) as Record<"rust" | "typescript", {source: string; forbidden: string[]}[]>;
  await Parser.init();
  const parser = new Parser();
  parser.setLanguage(await Parser.Language.load(join(dirname(Bun.resolveSync("tree-sitter-wasms/package.json", library)), "out/tree-sitter-rust.wasm")));
  try {
    for (const row of rows.rust) {
      const tree = parser.parse(row.source)!, names = new Set<string>();
      expect(tree.rootNode.hasError()).toBe(false);
      const visit = (node: Parser.SyntaxNode): void => {
        const trait = node.type === "impl_item" ? node.childForFieldName("trait")?.text.split("<")[0]!.split("::").at(-1) : undefined;
        if (trait && ["Mutation", "MutationDiff", "DiffAlgebra"].includes(trait)) names.add(trait);
        if (node.type === "function_item") {
          const name = node.childForFieldName("name")!.text, result = node.childForFieldName("return_type")?.text;
          if (name === "apply_to_artifact" || name.startsWith("diff_") && result?.endsWith("Diff")) names.add(name);
        }
        for (const child of node.namedChildren) visit(child);
      };
      visit(tree.rootNode); tree.delete();
      expect([...names].sort()).toEqual(row.forbidden);
      expect(semanticArtifactIoItems(row.source)).toEqual(row.forbidden);
    }
  } finally { parser.delete(); }
  for (const row of rows.typescript) {
    const file = ts.createSourceFile("boundary.ts", row.source, ts.ScriptTarget.Latest, true), names: string[] = [];
    for (const statement of file.statements) {
      if (ts.isExportDeclaration(statement) && statement.exportClause && ts.isNamedExports(statement.exportClause)) names.push(...statement.exportClause.elements.map(element => element.name.text));
      if (ts.isFunctionDeclaration(statement) || ts.isClassDeclaration(statement) || ts.isVariableStatement(statement)) {
        if (!statement.modifiers?.some(modifier => modifier.kind === ts.SyntaxKind.ExportKeyword)) continue;
        if (ts.isVariableStatement(statement)) names.push(...statement.declarationList.declarations.flatMap(declaration => ts.isIdentifier(declaration.name) ? [declaration.name.text] : []));
        else if (statement.name) names.push(statement.name.text);
      }
    }
    expect(names.filter(name => /(?:To|From)(?:Native)?Json(?:Text|Value|Projection)?$|Json(?:Text|Projection)$|^(?:decode|encode|write).*Json(?:Value)?$|^decode.*Protobuf$|^TxtProtobuf|^txtProtobuf(?:Key|String)$|^(?:render|infer).*Tikz(?:Plan)?$/u.test(name)).sort()).toEqual(row.forbidden);
    expect(schemaTypeScriptWireSymbols(row.source)).toEqual(row.forbidden);
  }
});

test("semantic diffs have independent text and binary IO owners", async () => {
  const fixture = JSON.parse(readFileSync(join(library, "🧪️tests/🧫️fixtures/🚪️artifact-diff-codec-ownership/🔣️.json"), "utf8")) as {cases: {semantic: string; text: string; binary: string; missing: string[]}[]};
  await Parser.init();
  const parser = new Parser();
  parser.setLanguage(await Parser.Language.load(join(dirname(Bun.resolveSync("tree-sitter-wasms/package.json", library)), "out/tree-sitter-rust.wasm")));
  const names = (source: string, trait: string, macro = ""): Set<string> => {
    const tree = parser.parse(source)!;
    expect(tree.rootNode.hasError()).toBe(false);
    const found = new Set<string>();
    const visit = (node: Parser.SyntaxNode): void => {
      if (node.type === "impl_item" && node.childForFieldName("trait")?.text.split("<")[0]!.split("::").at(-1) === trait) found.add(node.childForFieldName("type")!.text.split("<")[0]!.split("::").at(-1)!);
      if (macro && node.type === "macro_invocation" && node.childForFieldName("macro")?.text.split("::").at(-1) === macro) found.add(node.namedChildren.find(child => child.type === "token_tree")!.text.slice(1, -1).trim().split("::").at(-1)!);
      for (const child of node.namedChildren) visit(child);
    };
    visit(tree.rootNode);
    tree.delete();
    return found;
  };
  try {
    for (const row of fixture.cases) {
      const text = names(row.text, "DiffText", "diff_text"), binary = names(row.binary, "DiffBinary", "diff_binary");
      expect([...names(row.semantic, "MutationDiff")].filter(type => !text.has(type) || !binary.has(type)).sort()).toEqual(row.missing);
      expect(missingArtifactDiffWireTypes(row.semantic, row.text, row.binary)).toEqual(row.missing);
    }
  } finally { parser.delete(); }
});
const oracle = picomatch([
  "🧬️schema/{📸️snapshot,🔺️diff,🧬️mutations,💡️inferences}",
  "🧬️schema/🧬️mutations/➕️add-node", "🧬️schema/💡️inferences/📦️bounds",
  "🚪️io/{📝️text,💾️binary}/{📸️snapshot,🔺️diff,🧬️mutations,💡️inferences}", "🚪️io/🪶️sqlite/📸️snapshot",
  "🚪️io/{📝️text,💾️binary}/🧬️mutations/➕️add-node", "🚪️io/{📝️text,💾️binary}/💡️inferences/📦️bounds",
  "🚪️io/{📥️import/🧩️deserializers,📤️export/🧵️serializers}/🗿️artifacts/📄️txt",
]);

test("artifact IO ownership paths agree with independent glob oracles", () => {
  for (const [paths, accepted] of [[vector.accepted, true], [vector.rejected, false]] as const) {
    for (const path of paths) {
      expect(oracle(path), `oracle: ${path}`).toBe(accepted);
      expect(artifactFacetPathIsDeclared(path, taxonomy), path).toBe(accepted);
    }
  }
});

test("native artifact authoring places representations above semantic codecs", () => {
  const leaves: ArtifactScaffoldLeaf[] = [];
  newScaffoldIoTree("🚪️io", taxonomy, leaves);
  const paths = leaves.map(leaf => leaf.path);
  for (const representation of taxonomy.nativeRepresentationDirs) {
    for (const facet of taxonomy.ioSemanticCollectionDirNames) {
      expect(paths.some(path => path.startsWith(`🚪️io/${representation}/${facet}/`)), `${representation}/${facet}`).toBe(true);
    }
  }
  expect(paths.some(path => /^🚪️io\/(?:📸️snapshot|🔺️diff|🧬️mutations|💡️inferences)\//u.test(path))).toBe(false);
});


test("artifact IO ownership rejects misplaced directories, specs, inline codecs, and schema aliases", () => {
  const output = process.env.SEMIO_TEST_ARTIFACT_DIR;
  if (!output) throw Error("SEMIO_TEST_ARTIFACT_DIR must name caller-owned ticket output");
  mkdirSync(output, { recursive: true });
  const root = mkdtempSync(join(output, "artifact-io-ownership-"));
  const put = (path: string, content: string): void => {
    const full = join(root, "artifact", path);
    mkdirSync(dirname(full), { recursive: true });
    writeFileSync(full, content);
  };
  try {
    put("🧬️schema/📸️snapshot/🦀️.rs", "pub struct Snapshot;\n// impl ArtifactPack for Snapshot {}\nconst MESSAGE: &str = \"impl ArtifactDsl for Snapshot {}\";\npub use crate::standards::v1::subsets::text::schema::mutations::EditText;");
    put("🚪️io/💾️binary/📸️snapshot/🦀️.rs", "impl ArtifactPack for Snapshot {}");
    put("🚪️io/📝️text/🧬️mutations/➕️add-node/🦀️.rs", "impl OpText for AddNode {}");
    const progress: string[] = [];
    expect(artifactIoArchitectureBreaches(root, ["artifact"], taxonomy, { progress: event => progress.push(event.phase) })).toEqual([]);
    expect(progress.at(-1)).toBe("complete");
    expect(() => artifactIoArchitectureBreaches(root, ["artifact"], taxonomy, { cancelled: () => true })).toThrow("cancelled");
    put("🧬️schema/📸️snapshot/🦀️.rs", "impl ArtifactPack for Snapshot {}");
    put("🧬️schema/🧬️mutations/🦀️.rs", "#[path = \"../../🚪️io/💾️binary/🧬️mutations/🦀️.rs\"] pub mod binary;");
    put("🧬️schema/🔺️diff/📡️.protocol.semio", "protocol Diff {}");
    put("🦀️.rs", 'pub mod schema { #[path = "🚪️io/💾️binary/📸️snapshot/🦀️.rs"] pub mod wire; }');
    put("🧬️schema/🟦️.ts", 'export { decodeSnapshot } from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🚪️io/💾️binary/📸️snapshot/🟦️.ts";');
    mkdirSync(join(root, "artifact/🧬️schema/🧬️mutations/💾️binary"), { recursive: true });
    mkdirSync(join(root, "artifact/🚪️io/🧬️mutations/📝️text"), { recursive: true });
    expect(artifactIoArchitectureBreaches(root, ["artifact"], taxonomy).map(row => row.kind).sort()).toEqual([
      "artifact-io/facet-path", "artifact-io/facet-path", "artifact-io/schema-codec", "artifact-io/schema-codec-alias", "artifact-io/schema-codec-mount", "artifact-io/schema-wire-spec", "artifact-io/schema-codec-alias", "artifact-io/schema-codec-mount",
      "artifact-io/schema-codec-dependency",
      "artifact-io/schema-codec-dependency",
    ].sort());

    for (const source of ["impl DiffText for Diff {}", "impl DiffBinary for Diff {}", "protocol::io::diff_text!(Diff);", "protocol::io::diff_binary!(Diff);"]) {
      put("🧬️schema/🔺️diff/🦀️.rs", source);
      expect(artifactIoArchitectureBreaches(root, ["artifact"], taxonomy).some(row => row.scope.endsWith("🧬️schema/🔺️diff/🦀️.rs") && row.kind === "artifact-io/schema-codec")).toBe(true);
    }
    put("🚪️io/📝️text/🔺️diff/🦀️.rs", "impl MutationDiff<Snapshot> for Diff {}");
    put("🧬️schema/📸️snapshot/🟦️.ts", "export function snapshotToJsonText(value: unknown): string{return JSON.stringify(value)}");
    const sourceBreaches = artifactIoArchitectureBreaches(root, ["artifact"], taxonomy);
    expect(sourceBreaches.some(row => row.scope.endsWith("🚪️io/📝️text/🔺️diff/🦀️.rs") && row.kind === "artifact-io/io-semantic-implementation")).toBe(true);
    expect(sourceBreaches.some(row => row.scope.endsWith("🧬️schema/📸️snapshot/🟦️.ts") && row.kind === "artifact-io/schema-codec")).toBe(true);
    put("🧬️schema/🔺️diff/🦀️.rs", "impl MutationDiff<Snapshot> for Delta {}");
    put("🚪️io/📝️text/🔺️diff/🦀️.rs", "impl DiffText for Delta {}");
    expect(artifactIoArchitectureBreaches(root, ["artifact"], taxonomy).some(row => row.kind === "artifact-io/diff-completeness")).toBe(true);
    put("🚪️io/💾️binary/🔺️diff/🦀️.rs", "impl DiffBinary for Delta {}");
    expect(artifactIoArchitectureBreaches(root, ["artifact"], taxonomy).some(row => row.kind === "artifact-io/diff-completeness")).toBe(false);
    put("🧬️schema/📸️snapshot/🟦️.ts", "import {read} from '../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🧰️framework/🔨️modules/🚪️io/🪶️sqlite-snapshot/🟦️.ts';");
    expect(artifactIoArchitectureBreaches(root, ["artifact"], taxonomy).some(row => row.kind === "artifact-io/schema-codec-dependency")).toBe(true);
    for(const [source,forbidden] of [
      ['import{read}from"../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🧰️framework/🔨️modules/🚪️io/📝️text/🟦️.ts";',true],
      ['// import {read} from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🚪️io/💾️binary/🟦️.ts";\nexport const semantic=1;',false],
      ['const literal=\'import {read} from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🚪️io/💾️binary/🟦️.ts";\';',false],
    ] as const){
      put("🧬️schema/📸️snapshot/🟦️.ts",source);
      const syntax=ts.createSourceFile("boundary.ts",source,ts.ScriptTarget.Latest,true,ts.ScriptKind.TS);
      expect(syntax.statements.some(statement=>ts.isImportDeclaration(statement))).toBe(forbidden);
      expect(artifactIoArchitectureBreaches(root,["artifact"],taxonomy).some(row=>row.scope.endsWith("🧬️schema/📸️snapshot/🟦️.ts")&&row.kind==="artifact-io/schema-codec-dependency")).toBe(forbidden);
    }

  } finally { rmSync(root, { recursive: true, force: true }); }
});


test("artifact native IO authoring publishes its declared representation-first files", () => {
  const output = process.env.SEMIO_TEST_ARTIFACT_DIR;
  if (!output) throw Error("SEMIO_TEST_ARTIFACT_DIR must name caller-owned ticket output");
  mkdirSync(output, { recursive: true });
  const root = mkdtempSync(join(output, "artifact-io-authoring-"));
  const authoring = JSON.parse(readFileSync(join(library, "🧪️tests/🧫️fixtures/🪶️artifact-empty-facet-authoring/🔣️.json"), "utf8"));
  const owner = authoring.subsetSegments.join("/");
  mkdirSync(dirname(join(root, owner)), { recursive: true });
  try {
    const result = newScaffoldSubsetTree(root, owner, taxonomy, false);
    expect(result.created.map(path => path.slice(owner.length + 1)).sort()).toEqual([...authoring.subsetLayout].sort());
    expect(result.created.every(path => readFileSync(join(root, path), "utf8").length > 0)).toBe(true);
    expect(result.created.some(path => path.includes("/🪶️sqlite/"))).toBe(false);
  } finally { rmSync(root, { recursive: true, force: true }); }
});

test("artifact IO contracts and command registration parse independently", () => {
  const roots = ["🚪️io/🏛️architecture/🟦️.ts", "🏗️authoring/🗿️artifact-tree/🟦️.ts", "🏗️builder/🟦️.ts"].map(path => join(library, path));
  const program = ts.createProgram(roots, { target: ts.ScriptTarget.ESNext, module: ts.ModuleKind.ESNext, moduleResolution: ts.ModuleResolutionKind.Bundler, strict: true, noUncheckedIndexedAccess: true, allowImportingTsExtensions: true, skipLibCheck: true, noEmit: true, types: ["node", "bun"] });
  for (const root of roots) {
    const source = program.getSourceFile(root);
    expect(source).toBeDefined();
    expect([...program.getSyntacticDiagnostics(source), ...program.getSemanticDiagnostics(source)].map(diagnostic => ts.flattenDiagnosticMessageText(diagnostic.messageText, "\n"))).toEqual([]);
  }
  const packageRoot = join(library, "📦️packages/🟦️typescript");
  const targets = JSON.parse(readFileSync(join(packageRoot, "📋️project.json"), "utf8")).targets;
  const scripts = JSON.parse(readFileSync(join(packageRoot, "package.json"), "utf8")).scripts;
  for (const verb of ["test", "lint"]) {
    const id = `${verb}-artifact-io-ownership`;
    expect(targets[id].options.command).toBe(`repo ./📜️script.ts ${verb} artifact-io-ownership`);
    expect(scripts[id]).toBe(`repo run @semio-tech/repo-lib:${id}`);
  }
},{timeout:60000});

test("Rust schema rejects physical dependencies while admitting test-only probes",async()=>{
 const fixture=JSON.parse(readFileSync(join(library,"🧪️tests/🧫️fixtures/🚪️artifact-schema-dependencies/🔣️.json"),"utf8")) as {cases:{source:string;forbidden:string[]}[]};
 await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(join(dirname(Bun.resolveSync("tree-sitter-wasms/package.json",library)),"out/tree-sitter-rust.wasm")));
 try{for(const row of fixture.cases){const tree=parser.parse(row.source)!;expect(tree.rootNode.hasError()).toBe(false);const fragments:string[]=[],attributeDependencies:string[]=[];
 const visit=(node:Parser.SyntaxNode):void=>{let sibling=node.previousNamedSibling;while(sibling?.type==="attribute_item"){if(/^#\s*\[\s*cfg\s*\(\s*test\s*\)\s*\]/u.test(sibling.text))return;sibling=sibling.previousNamedSibling;}
 if(node.type==="attribute_item")for(const match of node.text.matchAll(/\b(?:serialize_controlled_with|deserialize_controlled_with|retire_with)\s*=\s*"([^"]*)"/gu))attributeDependencies.push(match[1]!);
 if(node.type==="identifier"||node.type==="field_identifier")fragments.push(node.text);if(node.type==="scoped_identifier")fragments.push(node.text.replace(/\s/gu,""));for(const child of node.namedChildren)visit(child);};visit(tree.rootNode);tree.delete();const code=fragments.join(" "),expected=new Set<string>();
 for(const name of["OpText","OpBinary","SqliteSnapshotControl","xml_document_from_text","xml_document_to_text","encode_op","decode_op","to_uri","parse_uri","parse_uri_controlled","to_coordinate","parse_coordinate"])if(fragments.includes(name))expected.add(name);
 for(const name of["serde_json","semio_framework_pack_json","semio_framework_io_schema","pack_rt::encode_wire_value","io::text","io::binary","io::sqlite"])if(code.includes(name)||attributeDependencies.some(path=>path.includes(name)))expected.add(name);
 if([code,...attributeDependencies].some(path=>/\bio::(?!text\b|binary\b|sqlite\b|import\b|export\b)/u.test(path)))expected.add("io::");
 expect([...expected].sort()).toEqual(row.forbidden);expect(schemaRustWireDependencies(row.source)).toEqual(row.forbidden);
 }}finally{parser.delete();}
});

test("TypeScript schema rejects the complete IO namespace independently",()=>{
 const fixture=JSON.parse(readFileSync(join(library,"🧪️tests/🧫️fixtures/🚪️artifact-schema-dependencies/🔣️.json"),"utf8")) as {typescript:{source:string;forbidden:boolean;testOnly?:boolean}[]};
 const output=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!output)throw Error("SEMIO_TEST_ARTIFACT_DIR must name caller-owned ticket output");mkdirSync(output,{recursive:true});const root=mkdtempSync(join(output,"schema-io-namespace-"));
 try{for(const row of fixture.typescript){const syntax=ts.createSourceFile("boundary.ts",row.source,ts.ScriptTarget.Latest,true,ts.ScriptKind.TS);const dependencies=syntax.statements.flatMap(statement=>ts.isImportDeclaration(statement)||ts.isExportDeclaration(statement)?statement.moduleSpecifier&&ts.isStringLiteral(statement.moduleSpecifier)?[statement.moduleSpecifier.text]:[]:[]);
 expect(dependencies.some(path=>/(?:^|\/)🚪️io(?:\/|$)/u.test(path))).toBe(row.forbidden);
 const owner=join(root,"artifact/🧬️schema",row.testOnly?"💡️inferences/📦️packages/🟦️typescript/🔬️probes":"📸️snapshot");mkdirSync(owner,{recursive:true});writeFileSync(join(owner,"🟦️.ts"),row.source);
 const testOnly=picomatch("**/🔬️probes/**",{dot:true})(join(owner,"🟦️.ts"));expect(testOnly).toBe(row.testOnly===true);
 expect(artifactIoArchitectureBreaches(root,["artifact"],taxonomy).some(breach=>breach.scope===join(owner,"🟦️.ts").slice(root.length+1)&&breach.kind==="artifact-io/schema-codec-dependency")).toBe(row.forbidden&&!testOnly);
 }}finally{rmSync(root,{recursive:true,force:true});}
});

test("TypeScript native parser dependencies belong to physical IO", () => {
 const vector=JSON.parse(readFileSync(join(library,"🧪️tests/🧫️fixtures/🚪️artifact-parser-dependencies/🔣️.json"),"utf8")) as {cases:{id:string;owner?:"io";testOnly?:boolean;source:string;forbidden:string[]}[]};
 const output=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!output)throw Error("SEMIO_TEST_ARTIFACT_DIR must name ticket output");mkdirSync(output,{recursive:true});const root=mkdtempSync(join(output,"native-parser-owner-"));
 try{for(const row of vector.cases){
  const syntax=ts.createSourceFile("parser.ts",row.source,ts.ScriptTarget.Latest,true),dependencies=new Set<string>();
  const visit=(node:ts.Node):void=>{if((ts.isImportDeclaration(node)||ts.isExportDeclaration(node))&&node.moduleSpecifier&&ts.isStringLiteral(node.moduleSpecifier))dependencies.add(node.moduleSpecifier.text);if(ts.isCallExpression(node)&&(node.expression.kind===ts.SyntaxKind.ImportKeyword||ts.isIdentifier(node.expression)&&node.expression.text==="require")&&node.arguments[0]&&ts.isStringLiteral(node.arguments[0]))dependencies.add(node.arguments[0].text);ts.forEachChild(node,visit);};visit(syntax);
  const physical=[...dependencies].filter(name=>name==="chevrotain"||name.startsWith("@chevrotain/")).sort();expect(physical,row.id).toEqual(row.forbidden);
  const owner=row.owner==="io"?"🚪️io/📝️text/💡️inferences":row.testOnly?"🧬️schema/💡️inferences/🔬️probes":"🧬️schema/💡️inferences",file=join(root,"artifact",owner,"🟦️.ts");mkdirSync(dirname(file),{recursive:true});writeFileSync(file,row.source);
  const found=artifactIoArchitectureBreaches(root,["artifact"],taxonomy).filter(breach=>breach.kind==="artifact-io/schema-codec-dependency");expect(found.length,row.id).toBe(row.forbidden.length&&row.owner!=="io"&&!row.testOnly?1:0);
  rmSync(join(root,"artifact"),{recursive:true,force:true});
 }}finally{rmSync(root,{recursive:true,force:true});}
});

test("TypeScript root implementations and IO semantic definitions have actual owners", () => {
 const vector=JSON.parse(readFileSync(join(library,"🧪️tests/🧫️fixtures/🚪️artifact-io-typescript-owners/🔣️.json"),"utf8")) as {cases:{owner:"root"|"io";source:string;forbidden:string[]}[]};
 const output=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!output)throw Error("SEMIO_TEST_ARTIFACT_DIR must name ticket output");mkdirSync(output,{recursive:true});const root=mkdtempSync(join(output,"typescript-owned-source-"));
 try{for(const row of vector.cases){
  const file=ts.createSourceFile("owner.ts",row.source,ts.ScriptTarget.Latest,true),defined:string[]=[];
  for(const statement of file.statements){
   if(!ts.isFunctionDeclaration(statement)&&!ts.isClassDeclaration(statement)&&!ts.isVariableStatement(statement))continue;
   if(!statement.modifiers?.some(modifier=>modifier.kind===ts.SyntaxKind.ExportKeyword))continue;
   if(ts.isVariableStatement(statement))defined.push(...statement.declarationList.declarations.flatMap(item=>ts.isIdentifier(item.name)?[item.name.text]:[]));
   else if(statement.name)defined.push(statement.name.text);
  }
  const expected=defined.filter(name=>row.owner==="root"?/(?:To|From)(?:Native)?Json(?:Text|Value|Projection)?$/u.test(name):/^(?:apply\w*(?:Diff|Mutation)|diff[A-Z]\w*)$/u.test(name)&&!/(?:To|From)Json$/u.test(name)).sort();expect(expected).toEqual(row.forbidden);
  const path=row.owner==="root"?"artifact/🟦️.ts":"artifact/🚪️io/📝️text/🔺️diff/🟦️.ts",scope=join(root,path);mkdirSync(dirname(scope),{recursive:true});writeFileSync(scope,row.source);
  const found=artifactIoArchitectureBreaches(root,["artifact"],taxonomy).filter(breach=>breach.kind===(row.owner==="root"?"artifact-io/root-codec-implementation":"artifact-io/io-semantic-implementation"));expect(found.length).toBe(row.forbidden.length?1:0);if(found[0])for(const name of row.forbidden)expect(found[0].reason).toContain(name);
  rmSync(join(root,"artifact"),{recursive:true,force:true});
 }}finally{rmSync(root,{recursive:true,force:true});}
});
