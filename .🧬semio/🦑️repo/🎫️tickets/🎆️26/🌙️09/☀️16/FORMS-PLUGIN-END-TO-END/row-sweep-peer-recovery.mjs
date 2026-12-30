import {readFile, writeFile} from "node:fs/promises";
import {createHash} from "node:crypto";
const root = "🧰️framework/🔨️modules/🖱️ui/🧬️contract/🧹️row-action-sweep/";
const paths = [root+"🟦️.ts", root+"🧪️tests/🔬️unit/🟦️.ts", root+"🦀️.rs", root+"🧪️tests/🔬️unit/🦀️.rs"];
async function read(peer) {
  const child = Bun.spawn(["repo", "fleet", "mesh", "call", peer, "read", `--input=${JSON.stringify({paths})}`, "--json"], {stdout:"pipe",stderr:"pipe"});
  const [out, code] = await Promise.all([new Response(child.stdout).text(),child.exited]);
  if(code) throw Error(`peer ${peer} failed`);
  const data = JSON.parse(out);
  if(!data.ok || data.result.rest.length) throw Error(`peer ${peer} incomplete`);
  return new Map(data.result.rows.map(row => [row.path,row]));
}
const [a,b] = await Promise.all([read("g1-m14"),read("g1-m18")]);
const sha = bytes => createHash("sha256").update(bytes).digest("hex");
const verified = new Map();
for(const file of paths) {
  const one=a.get(file),two=b.get(file);
  if(!one||!two||one.sha256!==two.sha256) throw Error(`peer mismatch: ${file}`);
  const bytes=Buffer.from(one.base64,"base64");
  if(sha(bytes)!==one.sha256) throw Error(`digest mismatch: ${file}`);
  if(file.endsWith("🦀️.rs") && sha(await readFile(file))!==one.sha256) throw Error(`Rust counterpart mismatch: ${file}`);
  verified.set(file,{bytes,hash:one.sha256});
}
for(const file of paths.filter(file=>file.endsWith("🟦️.ts"))) {
  const {bytes,hash}=verified.get(file);
  try {await writeFile(file,bytes,{flag:"wx"});console.log("restored",file,hash);} catch(error) {if(error.code!=="EEXIST")throw error;console.log("present",file);}
}
