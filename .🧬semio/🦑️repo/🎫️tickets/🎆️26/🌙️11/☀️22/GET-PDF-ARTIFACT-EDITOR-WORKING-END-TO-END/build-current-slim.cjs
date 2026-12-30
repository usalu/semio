const {existsSync,readFileSync}=require("node:fs");
const {spawnSync}=require("node:child_process");
const {join}=require("node:path");
const { finalOnlyOff } = require("./final-only-component-profile.cjs");
const profile=readFileSync(join(__dirname,"component-profile.txt"),"utf8").trim().split(/\r?\n/).flatMap(x=>["--config",x]);
const packageName = "semio-hub-stdio-pdf-1-7-editor-prototype-component";
profile.push(...require("./snapshot-opt-profile.cjs").snapshotOptArgument(process.env.PDF_SNAPSHOT_OPT_LEVEL));
for (const [units, owner] of [
  [process.env.PDF_SNAPSHOT_CODEGEN_UNITS, "semio-s-artifact-stdio-pdf-snapshot-2"],
  [process.env.PDF_COMPONENT_CODEGEN_UNITS, packageName],
]) {
  if (units === undefined) continue;
  if (units !== "32") throw new Error("Unsupported PDF code-generation candidate for " + owner);
  profile.push("--config", 'profile.dev.package."' + owner + '".codegen-units=32');
}
const name = process.argv[2] ?? "current-slim";
if (!/^[a-z][a-z0-9-]{0,40}$/u.test(name)) throw new Error("Invalid PDF component capture name");
const capture = join(__dirname, "🗑️generated", name + ".json");
const jobs = process.env.PDF_COMPONENT_JOBS ?? "3";
if (!/^[1-3]$/u.test(jobs)) throw new Error("Invalid PDF component Cargo job count");
const linkerMap = process.env.PDF_COMPONENT_LINK_MAP === "1" ? join(__dirname, "🗑️generated", name + ".map") : null;
const finalLto = process.env.PDF_COMPONENT_FINAL_LTO;
if (finalLto !== undefined && (finalLto !== "off" || linkerMap)) throw new Error("Unsupported final-only PDF LTO option");
const args=["cargo","--store=shared","--configuration=prototype","--parallelism="+jobs, "--capture="+capture,"--",linkerMap || finalLto ? "rustc" : "build","--manifest-path","🌎️hub/Cargo.toml","-p",packageName,"--lib","--target","wasm32-wasip2",...profile];
if (linkerMap) args.push("--", "-C", "link-arg=--Map=" + linkerMap);
if (finalLto === "off") args.push("--", ...finalOnlyOff);
if (process.argv[3] === "--plan") { console.log(JSON.stringify({args, linkerMap}, null, 2)); process.exit(0); }
const result=spawnSync("repo",args,{stdio:"inherit",env:{...process.env,CARGO_UNSTABLE_FEATURE_UNIFICATION:"true",CARGO_RESOLVER_FEATURE_UNIFICATION:"selected"}});
if (result.status === 0 && linkerMap && !existsSync(linkerMap)) console.warn("The compiler produced no optional linker map");
process.exit(result.status ?? 1);
