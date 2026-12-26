/** 🔂️ LAW: publishing keeps the release that was pushed, however often it runs before the next push, and never a release that only lay in the folder. Works on a throwaway repository in the temporary folder.
 * usage: publish-sequence-run.mjs */
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const script = join(dirname(fileURLToPath(import.meta.url)), "publish-site.ts"), work = mkdtempSync(join(tmpdir(), "publish-sequence-"));
const target = join(work, "folder"), stage = name => join(work, name);
const put = (root, path, text) => { mkdirSync(dirname(join(root, path)), { recursive: true }); writeFileSync(join(root, path), text); };
const git = (...args) => execFileSync("git", ["-C", target, "-c", "user.name=law", "-c", "user.email=law@localhost", "-c", "commit.gpgsign=false", ...args], { stdio: ["ignore", "pipe", "pipe"] }).toString().trim();
const push = () => { git("add", "-A"); git("commit", "-qm", "release"); git("update-ref", "refs/remotes/origin/main", "HEAD"); git("symbolic-ref", "refs/remotes/origin/HEAD", "refs/remotes/origin/main"); };
const release = (name, id) => { put(stage(name), "index.html", `<script src="/r/${id}/assets/a.js"></script>`); put(stage(name), `r/${id}/assets/a.js`, name); put(stage(name), "cad-assets/house.png", "house"); return stage(name); };
const publish = site => execFileSync(process.execPath, [script, "publish"], { env: { ...process.env, BOOT_LIVE_ROOT: work, SITE_STAGE: site, SITE_SESSION: stage("session"), SITE_TARGET: target }, stdio: ["ignore", "pipe", "pipe"] }).toString();
const has = path => existsSync(join(target, path));
let failed = 0;
const law = (name, ok) => { if (!ok) failed++; console.log(`${ok ? "ok  " : "FAIL"} ${name}`); };

mkdirSync(target);
execFileSync("git", ["init", "-q", target]);
git("remote", "add", "origin", join(work, "nowhere"));
put(target, "index.html", '<script src="/assets/old.js"></script>'); put(target, "assets/old.js", "flat"); put(target, "🧾️packed.json", "{}"); put(target, "cad-assets/house.png", "house"); put(target, "CNAME", "example"); push();
publish(release("second", "222222222222"));
law("the pushed release without folders is kept beside the first one with them", has("assets/old.js") && has("🧾️packed.json") && has("r/222222222222/assets/a.js") && readFileSync(join(target, "index.html"), "utf8").includes("222222222222") && has("CNAME"));
put(target, "assets/old.js", "overwritten by an unpushed publication");
publish(release("third", "333333333333"));
law("publishing again without a push restores the pushed files and drops the unpushed release", readFileSync(join(target, "assets/old.js"), "utf8") === "flat" && has("r/333333333333/assets/a.js") && !has("r/222222222222"));
push();
publish(release("fourth", "444444444444"));
law("after a push the pushed release is kept and the folders before releases go", has("r/333333333333/assets/a.js") && has("r/444444444444/assets/a.js") && !has("assets/old.js") && !has("🧾️packed.json"));
publish(release("fifth", "555555555555"));
law("twice without a push keeps exactly the pushed and the newest", has("r/333333333333/assets/a.js") && has("r/555555555555/assets/a.js") && !has("r/444444444444"));
const changed = release("sixth", "666666666666"); put(changed, "cad-assets/house.png", "another house");
let refused = false;
try { publish(changed); } catch (error) { refused = String(error.stderr).includes("changed under the same name"); }
law("a changed file that documents name by URL is refused and the folder stays", refused && has("r/555555555555/assets/a.js") && !has("r/666666666666"));
rmSync(work, { recursive: true, force: true });
console.log(failed ? `${failed} FAILED` : "all ok");
process.exit(failed ? 1 : 0);
