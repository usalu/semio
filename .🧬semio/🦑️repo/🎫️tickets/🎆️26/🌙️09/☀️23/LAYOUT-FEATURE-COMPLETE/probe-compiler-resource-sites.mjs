/** 🔬️ Runs an actual rustc proc macro with synthetic remapped source paths and original filesystem observations. */
import assert from "node:assert/strict";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import Ajv from "ajv";
import glob from "fast-glob";
import observationSchema from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🌳️inputs/🧮️compiler/🧬️schema/🔣️.json" with { type: "json" };
import readSchema from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️resources/🧬️schema/🔣️.json" with { type: "json" };
import fixture from "./compiler-resource-sites.json" with { type: "json" };

const workspace = process.cwd();
const generated = join(import.meta.dir, "🗑️generated");
await mkdir(generated, { recursive: true });
const scratch = await mkdtemp(join(generated, "compiler-sites-"));
const helper = resolve("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️resources/🧮️compiler/🦀️.rs");
const hash = resolve("🧰️framework/🔨️modules/🔏️hash/📦️packages/🦀️rust/🦀️.rs");
const rust = (file) => "r#\"" + file.split(process.platform === "win32" ? "\\" : "\0").join("/") + "\"#";
const source = join(scratch, "producer.rs"), caller = join(scratch, "caller.rs"), resources = join(scratch, "input");
const capture = join(scratch, "semio-compiler-resources"), deps = join(scratch, "caller.d"), macroName = "layout_roster_producer";
const library = join(scratch, process.platform === "darwin" ? "lib" + macroName + ".dylib" : process.platform === "win32" ? macroName + ".dll" : "lib" + macroName + ".so");
const hashes = join(scratch, "libsemio_framework_hash.rlib");
const environment = { ...process.env, CARGO_MANIFEST_DIR: scratch, CARGO_CRATE_NAME: fixture.caller,
  SEMIO_COMPILER_RESOURCE_ROOT: capture, RESOURCE_INPUT: resources };
const run = async args => {
  const child = Bun.spawn(["rustc", ...args], { cwd: workspace, env: environment, stdout: "pipe", stderr: "pipe" });
  const result = await Promise.all([child.exited, new Response(child.stdout).text(), new Response(child.stderr).text()]);
  assert.equal(result[0], 0, result.slice(1).join("\n"));
};
try {
  await mkdir(resources);
  await writeFile(join(resources, fixture.file), fixture.contents);
  await writeFile(source, `#![feature(proc_macro_tracked_path,proc_macro_tracked_env)]
extern crate proc_macro;
#[path=${rust(helper)}] mod resources;
#[proc_macro]pub fn observe(_:proc_macro::TokenStream)->proc_macro::TokenStream {
    resources::with_compiler_resources_v1(${rust(source)}, ".", proc_macro::Span::call_site().local_file(), proc_macro::tracked::env_var("SEMIO_COMPILER_RESOURCE_ROOT").ok(), |path|proc_macro::tracked::path(path),|| {
        let path=std::path::PathBuf::from(proc_macro::tracked::env_var("RESOURCE_INPUT").unwrap());
        assert_eq!(resources::read_to_string(path.join(${rust(fixture.file)}),(${rust(source)},line!())).unwrap(), ${rust(fixture.contents)});
        assert_eq!(resources::read_dir(path,(${rust(source)},line!())).unwrap().count(),1);
        "pub const ACTUAL: u8 = 7;".parse().unwrap()
    })
}
`);
  await writeFile(caller, `${macroName}::observe!();`);
  await run(["--edition","2021","--crate-type=rlib","--crate-name=semio_framework_hash",hash,"-o",hashes]);
  await run(["--edition","2024","--crate-type=proc-macro","--crate-name="+macroName,
    "--remap-path-prefix="+dirname(helper)+"="+fixture.workerAlias,
    "--remap-path-prefix="+scratch+"="+fixture.workerAlias,
    "--extern","semio_framework_hash="+hashes,source,"-o",library]);
  await run(["--edition","2024","--crate-type=rlib","--crate-name="+fixture.caller,
    "--extern",macroName+"="+library,"--emit","dep-info="+deps,"-Zchecksum-hash-algorithm=blake3",caller]);
  const captures=await glob("**/observation.json",{cwd:capture,absolute:true});
  assert.equal(captures.length,1);
  const witness=JSON.parse(await readFile(captures[0],"utf8"));
  const validate=new Ajv({strict:true}).addSchema(readSchema).compile(observationSchema);
  assert.ok(validate(witness),JSON.stringify(validate.errors));
  assert.equal(witness.producer.source,source);
  assert.equal(witness.caller.source,caller);
  assert.deepEqual(witness.resources.map(record=>record.operation.name),fixture.expectedOperations);
  assert.ok(witness.resources.every(record=>record.operation.source===helper&&record.callsite.source===source));
  const sourceLines=(await readFile(source,"utf8")).split("\n");
  assert.match(sourceLines[witness.resources[0].callsite.line-1],/::read_to_string\(/u);
  assert.match(sourceLines[witness.resources[1].callsite.line-1],/::read_dir\(/u);
  assert.equal(witness.resources[0].sha256,Buffer.from(await crypto.subtle.digest("SHA-256",Buffer.from(fixture.contents))).toString("hex"));
  assert.deepEqual(witness.resources[1].entries.map(row=>row.path).sort(),await glob("*",{cwd:resources,absolute:true}));
  assert.ok((await readFile(deps,"utf8")).includes(captures[0]));
  console.log(JSON.stringify({ remappedSource:fixture.workerAlias, verifiedResources:witness.resources.length,
    validAuthoredOperationAndCallsite:true, registeredInActualDepInfo:true }));
} finally {
  await rm(scratch,{recursive:true,force:true});
}
