import assert from "node:assert/strict";
import { mkdir } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";

const [root, ticket, run] = process.argv.slice(2);
const log = await Bun.file(".cache/f/runs/" + run + "/output.log").text();
const artifacts = log.split("\n").flatMap(line => {
  if (!line.startsWith('{"reason":"compiler-artifact"')) return [];
  try { return [JSON.parse(line)]; } catch { return []; }
});
const names = ["semio_s_artifact_stdio_xlsx_base_workbook_selection","semio_s_artifact_stdio_xlsx_base_vocabulary","semio_s_artifact_stdio_xml","serde_json"];
const libs = await Promise.all(names.map(async name => {
  const match = artifacts.findLast(row => row.target.name === name && row.filenames.some(file => file.endsWith(".rlib")));
  const file = match?.filenames.find(file => file.endsWith(".rlib"));
  assert(file && await Bun.file(file).exists(), "verified Cargo library has expired for " + name);
  return [name, file];
}));
const output = join(ticket, "🗑️generated", "defined-name-lookup");
await mkdir(output, {recursive:true});
const probe = join(output, "probe.rs");
const binary = join(output, process.platform === "win32" ? "probe.exe" : "probe");
const mod = JSON.stringify(resolve(root, "defined-name-lookup.rs")).replaceAll("\\", "/");
await Bun.write(probe, [
  "pub use semio_s_artifact_stdio_xlsx_base_workbook_selection::{WorkbookSheetsCursor, WorksheetAttributeCursor, exact_attribute};",
  "#[path = " + mod + "]",
  "mod defined_name_lookup;",
].join("\n"));
const directories = [...new Set(artifacts.flatMap(row => row.filenames).filter(file => /\.(rlib|rmeta|dylib|so|dll)$/.test(file)).map(dirname))];
const response = join(output, "args.rsp");
await Bun.write(response, ["--edition=2024","--test",probe,"-o",binary,...libs.flatMap(([name,file])=>["--extern",name+"="+file]),...directories.flatMap(path=>["-L","dependency="+path])].join("\n"));
const tool = Bun.spawnSync(["repo","tools","exec","--light","rustc","--","@"+response], {stdout:"inherit",stderr:"inherit"});
if (tool.exitCode !== 0) process.exit(tool.exitCode);
const law = Bun.spawnSync([binary],{stdout:"inherit",stderr:"inherit"});
process.exitCode = law.exitCode;
