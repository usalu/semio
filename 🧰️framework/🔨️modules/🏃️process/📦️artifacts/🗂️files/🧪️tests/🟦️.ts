import assert from "node:assert/strict";
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, writeFileSync, lstatSync, utimesSync, symlinkSync, rmSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { spawnSync } from "node:child_process";

type Corpus = { schema: string; writes: readonly { name: string; initial: string; initialBase64?: string; next: string; rewritten: boolean }[]; collections: readonly { name: string; files: Readonly<Record<string, string>>; ordered: readonly string[] }[]; refusals: readonly string[] };

/** 🧰️ Checks neutral file publication and traversal against portable vectors and independent tools. */
export async function testArtifactFiles(outputDirectory: string): Promise<void> {
  const owner = join(dirname(fileURLToPath(import.meta.url)), "..");
  const source = join(owner, "🟦️.ts"), corpus = JSON.parse(readFileSync(join(owner, "🧪️tests/🧫️fixtures/🔣️.json"), "utf8")) as Corpus;
  const require = createRequire(import.meta.url);
  const { writeGeneratedFileIfChanged, collectArtifactFiles } = await import(pathToFileURL(source).href);
  mkdirSync(outputDirectory, { recursive: true });
  const temporary = mkdtempSync(join(outputDirectory, "artifact-files-"));
  try {
    for (const row of corpus.writes) {
      const target = join(temporary, `${row.name}.txt`);
      const initial=row.initialBase64===undefined?Buffer.from(row.initial):Buffer.from(row.initialBase64,"base64"),next=Buffer.from(row.next);
      assert.equal(!initial.equals(next),row.rewritten,row.name+" independent byte oracle");
      writeFileSync(target, initial); utimesSync(target, 946684800, 946684800);
      const before = lstatSync(target,{bigint:true});
      assert.equal(writeGeneratedFileIfChanged(target, row.next), row.rewritten, row.name);
      assert.deepEqual(readFileSync(target), Buffer.from(row.next), row.name);
      const after=lstatSync(target,{bigint:true});assert.deepEqual(readdirSync(temporary).filter(name=>name.endsWith(".tmp")),[],row.name+" leaves no staged file");assert.equal(after.mtimeNs === before.mtimeNs, !row.rewritten, row.name);if(!row.rewritten)assert.deepEqual([after.dev,after.ino,after.size,after.ctimeNs],[before.dev,before.ino,before.size,before.ctimeNs],row.name+" no-op file identity");
    }
    for (const row of corpus.collections) {
      const root = join(temporary, row.name); mkdirSync(root);
      for (const [file, bytes] of Object.entries(row.files)) { const path = join(root, file); mkdirSync(dirname(path), { recursive: true }); writeFileSync(path, bytes); }
      const actual = await collectArtifactFiles(root);
      const oracle = (await require("fast-glob")("**/*", { cwd: root, dot: true, onlyFiles: true, followSymbolicLinks: false })).sort();
      assert.deepEqual([...actual.keys()], row.ordered, row.name); assert.deepEqual([...actual.keys()], oracle, row.name);
      for (const [file, path] of actual) { const expected=row.files[file];if(expected===undefined)throw Error("Actual artifact fixture key required");assert.deepEqual(readFileSync(path),Buffer.from(expected)); }
    }
    const root = join(temporary, "regular"); mkdirSync(root);
    const file = join(root, "file.txt"); writeFileSync(file, "bytes");
    const rootLink = join(temporary, "root-link"); symlinkSync(root, rootLink, process.platform === "win32" ? "junction" : "dir");
    const fileLink = join(root, "linked-entry"),linkTarget=process.platform==="win32"?join(temporary,"link-target"):file;
    if(process.platform==="win32")mkdirSync(linkTarget);symlinkSync(linkTarget,fileLink,process.platform==="win32"?"junction":"file");assert.equal(lstatSync(fileLink).isSymbolicLink(),true);
    for (const refusal of corpus.refusals) {
      switch (refusal) {
        case "generated-directory": assert.throws(() => writeGeneratedFileIfChanged(root, "x"), /Invalid generated file/); break;
        case "generated-link": assert.throws(() => writeGeneratedFileIfChanged(fileLink, "x"), /Invalid generated file/); break;
        case "artifact-file-root": await assert.rejects(() => collectArtifactFiles(file), /Regular artifact root required/); break;
        case "artifact-link-root": await assert.rejects(() => collectArtifactFiles(rootLink), /Regular artifact root required/); break;
        case "artifact-link-child": await assert.rejects(() => collectArtifactFiles(root), /Single-link regular artifact file required/); break;
        case "cancelled-before-walk": { const controller = new AbortController(); controller.abort(); await assert.rejects(() => collectArtifactFiles(root, controller.signal), /abort/i); break; }
        default: assert.fail(`Unknown portable refusal: ${refusal}`);
      }
    }
    const bundled = join(temporary, "artifact-files.mjs");
    const result = await require("esbuild").build({ entryPoints: [source], outfile: bundled, bundle: true, platform: "node", format: "esm", metafile: true });
    const inputs = Object.keys(result.metafile.inputs).map((path: string) => path.replaceAll("\\", "/"));
    assert.ok(inputs.includes(source.substring(process.cwd().length + 1).replaceAll("\\", "/")) && inputs.every(path => !path.includes("node_modules")), "the bundle holds the module and its own repository imports only");
    const program = `const api = await import(${JSON.stringify(pathToFileURL(bundled).href)}); const rows = JSON.parse(${JSON.stringify(JSON.stringify(corpus.collections))}); const output=[]; for(const row of rows)output.push([...await api.collectArtifactFiles(${JSON.stringify(temporary)}+'/'+row.name)].map(([key])=>key)); console.log(JSON.stringify(output));`;
    const tools = spawnSync("repo", ["tools", "list", "--json"], { encoding: "utf8", timeout: 120000 });
    assert.equal(tools.status, 0, `repo tools list failed / repo tools list ist fehlgeschlagen: ${tools.stderr}`);
    const registered = new Map((JSON.parse(tools.stdout) as readonly { id: string; command: string }[]).map(tool => [tool.id, tool.command]));
    for (const runtime of ["bun", "node"]) {
      const command = registered.get(runtime);
      assert.ok(command !== undefined && existsSync(command), `The ${runtime} runtime is not provisioned: run \`repo tools setup\` / Die Laufzeit ${runtime} ist nicht bereitgestellt: \`repo tools setup\` ausführen`);
      const child = spawnSync(command, ["--input-type=module", "-e", program], { encoding: "utf8", timeout: 15000 });
      assert.equal(child.status, 0, `${runtime}: ${child.stderr}`); assert.deepEqual(JSON.parse(child.stdout), corpus.collections.map(row => row.ordered));
    }
  } finally { rmSync(temporary, { recursive: true, force: true }); }
}
