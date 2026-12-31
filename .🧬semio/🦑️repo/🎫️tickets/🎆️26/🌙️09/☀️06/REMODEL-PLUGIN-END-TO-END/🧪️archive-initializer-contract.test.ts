import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";
import Ajv from "ajv";

const plugin = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin";
const trait = plugin + "/📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs";
const ingress = plugin + "/🧵️instance/📄️docs/🦠️envelope/📥️staging/🚪️ingress/🦀️.rs";
const replay = "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🏗️initialization/🔁️replay/🦀️.rs";
const fixture = new URL("./🧫️archive-initializer-contract.json", import.meta.url);
const compact = (s: string) => s.replace(/\s+/g, "");
const section = (s: string, from: string, to: string) => { const a=s.indexOf(from), b=s.indexOf(to,a+from.length); return a<0 || b<0 ? "" : compact(s.slice(a,b)); };
test("archive admission preserves the quoted replay initializer and identity", async () => {
 const law = JSON.parse(await readFile(fixture, "utf8"));
 expect(new Ajv().validate({type:"object",required:["declaration","admission","replay"],additionalProperties:false,properties:Object.fromEntries(["declaration","admission","replay"].map(k=>[k,{type:"array",minItems:1,items:{type:"string",minLength:1}}]))},law)).toBe(true);
 const source = { declaration: section(await readFile(trait,"utf8"),"fn original_genesis_initializer_demand", "fn validate_document_store_publication"), admission: section(await readFile(ingress,"utf8"),"fn archive_parent_demands", "let (envelope, owners) = parent.pair.take()"), replay: section(await readFile(replay,"utf8"),"pub fn awaiting_envelope(", "pub fn receive_original_envelope_with_owners") };
 const accepts = (actual: Record<string,string>) => Object.entries(law).every(([key,parts]) => (parts as string[]).every(part => actual[key].includes(compact(part))));
 expect(accepts(source)).toBe(true);
 for (const [key, parts] of Object.entries(law)) for (const part of parts as string[]) expect(accepts({...source,[key]:source[key].split(compact(part)).join("missing")})).toBe(false);
});
