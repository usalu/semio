import { createHash } from "node:crypto";
import { mkdir, writeFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const root = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any";
const modulePaths = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🧭️module-paths/🟦️.ts";
const { modulePathFindingsV1 } = await import(pathToFileURL(resolve(modulePaths)).href);
const initial = [
  "🚪️io/🎬️scene-assembly/🦀️.rs",
  "🧬️schema/🧬️mutations/💎️material/🏷️rename/📦️packages/🦀️rust/🦀️.rs",
  "🧬️schema/🧬️mutations/🧩️composite/🦀️.rs",
].map((path) => root + "/" + path);

type GateRow = { path: string; error?: string; bytes: number; sha256: string; base64: string };
async function read(origin: string, paths: string[]): Promise<Map<string, GateRow>> {
  const request = JSON.stringify({ paths });
  const result = Bun.spawn(["repo","fleet","mesh","call",origin,"read","--input="+request,"--json"], {
    env: { ...process.env, SEMIO_REPO_SEAL: "sealed", SEMIO_HOST_CAPACITY: "off", SEMIO_LANGUAGE: "en" },
    stdout: "pipe", stderr: "pipe",
  });
  const [out, err, exit] = await Promise.all([new Response(result.stdout).text(), new Response(result.stderr).text(), result.exited]);
  const line = out.split("\n").find((line) => line.startsWith('{"ok":true,"verb":"read"'));
  if (!line || exit !== 0) throw Error(origin + " read refused: " + err.split("\n").at(-2));
  const packet = JSON.parse(line);
  if (packet.target !== origin) throw Error("Unexpected gate authority "+packet.target);
  return new Map(packet.result.rows.map((row: GateRow) => [row.path, row]));
}

const alreadyTried = new Set<string>();
let work = initial;
while (work.length) {
  const candidates = [...new Set<string>(modulePathFindingsV1(process.cwd(),work).map((row: { detail: { target: string } }) => row.detail.target.split(" | ")[0]!))].filter((path) => path.startsWith(root+"/") && path.endsWith(".rs") && [...resolve(path)].length <= 256 && !alreadyTried.has(path));
  work = [];
  for (let offset=0;offset<candidates.length;offset+=4) {
    const paths = candidates.slice(offset,offset+4);
    for(const path of paths) alreadyTried.add(path);
    let peers;
    try {
      peers = await Promise.all(["g1-m20","g1-m21"].map((origin) => read(origin,paths)));
    } catch (error) {
      console.error(String(error));
      continue;
    }
    for (const path of paths) {
      const first=peers[0]!.get(path), second=peers[1]!.get(path);
      if (!first?.base64 || !second || (second.error !== "missing" && (first.sha256!==second.sha256 || first.base64!==second.base64))) {
        console.log("Unresolved",path,first?.error??first?.sha256??"unreturned",second?.error??second?.sha256??"unreturned");
        continue;
      }
      const bytes=Buffer.from(first.base64,"base64"), sha=createHash("sha256").update(bytes).digest("hex");
      if (bytes.length!==first.bytes || sha!==first.sha256) throw Error("Invalid fleet bytes "+path);
      await mkdir(dirname(path),{recursive:true});
      try {
        await writeFile(path,bytes,{flag:"wx"});
        console.log(second.error==="missing"?"Restored from g1-m20":"Restored from both replicas",bytes.length,sha,path);
      } catch (error) {
        if ((error as NodeJS.ErrnoException).code!=="EEXIST") throw error;
        console.log("Already present",path);
      }
      work.push(path);
    }
  }
}
const remaining=modulePathFindingsV1(process.cwd(),[...initial,...alreadyTried].filter((path)=>Bun.file(path).size>0));
console.log("Restoration requests",alreadyTried.size,"Remaining candidate findings",remaining.length);
for(const row of remaining) console.log("Remaining",row.detail.target);
process.exit(remaining.length ? 1 : 0);
