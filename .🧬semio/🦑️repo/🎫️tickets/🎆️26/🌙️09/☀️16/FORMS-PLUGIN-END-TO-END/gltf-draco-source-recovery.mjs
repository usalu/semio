import { createHash } from "node:crypto";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname, join, relative, resolve } from "node:path";

const workspace = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf";
const source = workspace + "/🏅️standards/🔖️2.0/🪆️subsets/♾️any";
const decoder = source + "/🚪️io/🐉️draco";
const packageOwner = decoder + "/📦️packages/🦀️rust";
const io = source + "/🚪️io/🦀️.rs";
const manifest = workspace + "/Cargo.toml";
const peers = ["g1-server", "g1-m17"];

const digest = bytes => createHash("sha256").update(bytes).digest("hex");

async function ask(peer, verb, input) {
  const child = Bun.spawn(["repo", "fleet", "mesh", "call", peer, verb, "--input=" + JSON.stringify(input), "--json"], {stdout:"pipe", stderr:"pipe"});
  const deadline = setTimeout(() => child.kill("SIGTERM"), 25_000);
  try {
    const [stdout, stderr, status] = await Promise.all([new Response(child.stdout).text(), new Response(child.stderr).text(), child.exited]);
    if (status !== 0) throw new Error(`${peer} ${verb} exited ${status}: ${stderr.trim()}`);
    const {ok, result} = JSON.parse(stdout);
    if (!ok || result.rest.length || result.truncated?.length) throw new Error(`${peer} provided an incomplete ${verb}`);
    return result.rows;
  } finally { clearTimeout(deadline); }
}

async function inventory(peer) {
  const files = [];
  let dirs = [decoder];
  while (dirs.length) {
    const listing = await ask(peer, "listing", {dirs});
    if (listing.length !== dirs.length) throw new Error(`${peer} omitted a directory`);
    dirs = [];
    for (const {dir, entries} of listing) {
      if (dir !== decoder && !dir.startsWith(decoder + "/")) throw new Error(`Unexpected directory ${dir}`);
      for (const [name, kind, bytes] of entries) {
        if (typeof name !== "string" || !name || /[/\\]/u.test(name) || name === "." || name === "..") throw new Error("Unsupported listing name");
        const path = dir + "/" + name;
        if (resolve(path).length > 256) throw new Error(`Long local path ${path}`);
        if (kind === "d") dirs.push(path);
        else if (kind === "f" && Number.isSafeInteger(bytes) && bytes > 0) files.push({path, bytes});
        else throw new Error(`Unsupported listing entry ${path}`);
      }
    }
    if (files.length > 100 || dirs.length > 32) throw new Error("Decoder inventory exceeded audit limits");
  }
  return files.sort((a,b) => a.path < b.path ? -1 : a.path > b.path ? 1 : 0);
}

async function collect(peer, paths) {
  const files = new Map();
  for (let offset = 0; offset < paths.length; offset += 4) {
    const rows = await ask(peer, "read", {paths:paths.slice(offset,offset+4)});
    for (const row of rows) {
      if (!row.sha256 || typeof row.base64 !== "string" || !paths.includes(row.path)) throw new Error(`${peer} has no verified bytes for ${row.path}`);
      const bytes = Buffer.from(row.base64, "base64");
      if (bytes.length !== row.bytes || digest(bytes) !== row.sha256) throw new Error(`${peer} bad digest for ${row.path}`);
      files.set(row.path, bytes);
    }
  }
  if (files.size !== paths.length) throw new Error(`${peer} omitted decoder bytes`);
  return files;
}

const [first, second] = await Promise.all(peers.map(inventory));
if (JSON.stringify(first) !== JSON.stringify(second)) throw new Error("Signed peers disagree on the decoder file inventory");
const paths = first.map(file => file.path);
if (!paths.includes(packageOwner + "/Cargo.toml") || !paths.includes(packageOwner + "/🦀️.rs")) throw new Error("Missing Draco package entry");
console.log(JSON.stringify({files:first.map(({path,bytes})=>[path.slice(decoder.length+1),bytes]),totalBytes:first.reduce((sum,file)=>sum+file.bytes,0)}));
if (process.argv.includes("--inventory")) process.exit(0);
const [a,b] = await Promise.all(peers.map(peer => collect(peer,[...paths,io,manifest])));
for (const path of [...paths,io,manifest]) if (!a.get(path)?.equals(b.get(path))) throw new Error(`Signed peers disagree at ${path}`);
if (!(await readFile(io)).equals(a.get(io))) throw new Error("Local glTF I/O importer differs");
const localManifest = await readFile(manifest, "utf8");
const signedManifest = a.get(manifest).toString("utf8");
const exactDecoderRegistration = decoder.slice(workspace.length+1)+"/📦️packages/🦀️rust";
for (const text of [localManifest,signedManifest]) {
  if (!text.includes(`"${exactDecoderRegistration}"`) || !text.includes("[workspace.dependencies.semio-s-artifact-stdio-gltf-draco]")) {
    throw new Error("Missing exact workspace Draco package registration");
  }
}
for (const path of paths.filter(path => path.endsWith(".rs"))) {
  const bytes = a.get(path);
  const links = bytes.toString("utf8").matchAll(/(?:#\[path\s*=\s*|include_(?:bytes|str)!\(\s*)"([^"]+)"/gu);
  for (const [, target] of links) {
    const full = join(dirname(path),target).split("\\").join("/");
    if (full.startsWith(decoder + "/") && !a.has(full)) throw new Error(`Draco source closure missing ${full} from ${path}`);
  }
}
console.log("Matching I/O importer",digest(a.get(io)));
console.log("Exact decoder registration in local and signed glTF workspace",digest(Buffer.from(localManifest)),digest(a.get(manifest)));
for (const path of paths) {
  const existing = await readFile(path).catch(error=>{ if(error.code==="ENOENT") return undefined; throw error; });
  if (existing && !existing.equals(a.get(path))) throw new Error(`Current decoder bytes differ at ${path}`);
}
const packageManifest = packageOwner + "/Cargo.toml";
for (const path of [...paths.filter(path => path !== packageManifest),packageManifest]) {
  const bytes = a.get(path);
  if (process.argv.includes("--restore")) {
    await mkdir(dirname(path),{recursive:true});
    try { await writeFile(path,bytes,{flag:"wx"}); }
    catch (error) {
      if (error.code !== "EEXIST" || !(await readFile(path)).equals(bytes)) throw error;
    }
  }
  console.log(process.argv.includes("--restore")?"present":"eligible",relative(decoder,path),digest(bytes));
}
