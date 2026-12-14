import {createHash} from "node:crypto";
import {existsSync, readFileSync, mkdirSync, mkdtempSync, renameSync, writeFileSync} from "node:fs";
import {dirname, join} from "node:path";

const generated = join(import.meta.dir, "🗑️generated");
const stage = join(generated, "zfm-house-bcf-roofs-and-source-ear-preview");
const target = join(generated, "house-slab-ear-regression-exact-outcome");
const hash = (bytes: string | Buffer) => createHash("sha256").update(bytes).digest("hex");
function verified(path: string, pin: string) {
    const bytes = readFileSync(path);
    if (hash(bytes) !== pin) throw Error("Changed input " + path);
    return bytes.toString();
}
function replaceUnique(source: string, match: string, replacement: string) {
    if (source.split(match).length !== 2) throw Error("Changed test anchor " + match);
    return source.replace(match, replacement);
}
const inventory: [string, string, string, string][] = JSON.parse(verified(join(stage, "inventory.json"), "58af2c98396497275f319e164b9f90908159def421ce6a13b684e903ef08778d"));
const row = inventory.find(([path]) => path.endsWith("/⬜️slabs/🧪️tests/🔬️unit/🦀️.rs"));
if (!row || existsSync(target)) throw Error("Unexpected bridge fixture state");
const [path, live, base] = row;
verified(path, live);
const source = verified(join(stage, "tree", path), base);
const scoped = 'Ok(true) => { ear_done = true; break; }, Ok(false) => {}, Err(_) => { ear_refused = true; break; },';
let result = replaceUnique(source, scoped, `Ok(true) => { ear_done = true; break; },
                    Ok(false) => {},
                    Err(error) => {
                        let description = format!("{error:?}");
                        assert!(refined.is_some() && (
                            description.contains("issued ear fallback or deferred split unsupported") ||
                            description.contains("issued collinear or deferred ear edit unsupported")
                        ), "unexpected paid ear refusal: {description}");
                        ear_refused = true;
                        break;
                    },`);
const count = "                assert_eq!(count, warm.triangles.len());";
result = replaceUnique(result, count, count + "\n                if refined.is_none() { assert_eq!(count, n - 2, \"unbridged convex outer ring\"); }");
const pending = mkdtempSync(target + "-");
const destination = join(pending, "tree", path);
mkdirSync(dirname(destination), {recursive: true});
writeFileSync(destination, result);
const manifest = JSON.stringify([[path, live, base, hash(result)]]) + "\n";
writeFileSync(join(pending, "updates.json"), manifest);
renameSync(pending, target);
console.log(JSON.stringify({manifest: hash(manifest)}));
