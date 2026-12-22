import {createHash} from "node:crypto";
import {createRequire, isBuiltin} from "node:module";
import {mkdir, readFile, writeFile} from "node:fs/promises";
import {join, dirname} from "node:path";
import {execFileSync} from "node:child_process";
import {gzipSync} from "node:zlib";

const [lockPath, destination, schemaPath] = process.argv.slice(2);
const lock = await readFile(lockPath, "utf8");
const packages = ["ajv", "fast-deep-equal", "fast-uri", "json-schema-traverse", "require-from-string"];
await Promise.all(packages.map(async name => {
  const pattern = new RegExp(`^    "${name}": \\[\\s*"${name}@([^"]+)",[\\s\\S]*?"(sha512-[A-Za-z0-9+/=]+)"`, "m");
  const match = pattern.exec(lock);
  if (!match) throw Error(`Missing exact lock pin for ${name}`);
  const [, version, integrity] = match;
  const response = await fetch(`https://registry.npmjs.org/${name}/-/${name}-${version}.tgz`, {signal: AbortSignal.timeout(20000)});
  if (!response.ok) throw Error(`Registry returned ${response.status} for ${name}`);
  const bytes = Buffer.from(await response.arrayBuffer());
  if (`sha512-${createHash("sha512").update(bytes).digest("base64")}` !== integrity) throw Error(`Integrity mismatch for ${name}`);
  const archive = join(destination, `${name}.tgz`);
  const directory = join(destination, "node_modules", name);
  await mkdir(directory, {recursive: true});
  await writeFile(archive, bytes);
  execFileSync("/usr/bin/tar", ["-xzf", archive, "-C", directory, "--strip-components=1"], {timeout: 10000});
}));

const require = createRequire(join(destination, "package.json"));
const Ajv = require("ajv");
new Ajv({strict: true}).compile(JSON.parse(await readFile(schemaPath, "utf8")));
const fence = join(destination, "node_modules") + "/";
const modules = Object.keys(require.cache).filter(path => path.startsWith(fence));
const ids = new Map(modules.map((path, index) => [path, index]));
const sources = await Promise.all(modules.map(async path => {
  const source = await readFile(path, "utf8");
  const imports = {};
  const resolve = createRequire(path).resolve;
  for (const match of source.matchAll(/\brequire\(\s*["']([^"'\r\n]+)["']\s*\)/gu)) {
    const name = match[1];
    if (isBuiltin(name)) continue;
    const target = ids.get(resolve(name));
    if (target !== undefined) imports[name] = target;
  }
  return {filename: path, directory: dirname(path), imports, source: path.endsWith(".json") ? "module.exports = " + source : source};
}));
const entry = ids.get(require.resolve("ajv"));
const encoded = gzipSync(JSON.stringify(sources)).toString("base64");
await writeFile(join(destination, "ajv-inline.js"), `
import {gunzipSync as unpackOracleModules} from "node:zlib";
const oracleModules = JSON.parse(unpackOracleModules(Buffer.from(${JSON.stringify(encoded)}, "base64")));
const oracleModuleCache = new Map();
function readOracleModule(id) {
  if (oracleModuleCache.has(id)) return oracleModuleCache.get(id).exports;
  const row = oracleModules[id];
  const module = {exports: {}};
  oracleModuleCache.set(id, module);
  const localRequire = name => Object.hasOwn(row.imports, name)
    ? readOracleModule(row.imports[name]) : require(name);
  new Function("module", "exports", "require", "__filename", "__dirname", row.source)(
    module, module.exports, localRequire, row.filename, row.directory,
  );
  return module.exports;
}
const Ajv = readOracleModule(${entry});
`);
