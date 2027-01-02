import { readFile, writeFile } from "node:fs/promises";
import { dirname, relative, resolve } from "node:path";
import { createRustSourceAnalysisV1, readRustSourceClosureV1, rustSourceCountsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";

export const paths = ["🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/📥️natural-file/🦀️.rs","🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🗂️natural-file-and-media-artifacts/🦀️.rs","🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🗂️natural-file-and-media-artifacts/🧪️tests/🔬️streamed-decode/🦀️.rs"];
const framework = [
  [
    "/// 🚰️ Moves the contiguous or the paged original source into a streamed decoder once the scheduler funds its frame.\npub fn admit_streamed_natural_decode<T: Send + 'static>(\n    bytes: &mut Option<Vec<u8>>, paged: &mut Option<NaturalFilePagedSource>, contract: semio_framework::ToolExecutionContract,\n    stream: impl FnOnce() -> Box<dyn NaturalFileStream<T>>, receiving: &mut Option<NaturalFileDecodeOwner<T>>, context: &mut semio_framework_job::StepContext<'_>,\n) -> Result<bool, semio_framework_job::OriginalTurnFailure> {\n    use semio_framework_value::ValueRefusalKind;",
    "/// 🚰️ Moves the contiguous or the paged original source into a streamed decoder once the scheduler funds its frame.\npub fn admit_streamed_natural_decode<T: Send + 'static>(\n    bytes: &mut Option<Vec<u8>>, paged: &mut Option<NaturalFilePagedSource>, contract: semio_framework::ToolExecutionContract,\n    stream: impl FnOnce() -> Box<dyn NaturalFileStream<T>>, receiving: &mut Option<NaturalFileDecodeOwner<T>>, context: &mut semio_framework_job::StepContext<'_>,\n) -> Result<bool, semio_framework_job::OriginalTurnFailure> {\n    match try_admit_streamed_natural_decode(bytes, paged, contract, || Ok::<_, std::convert::Infallible>(stream()), receiving, context)? {\n        StreamedNaturalAdmission::Pending => Ok(false),\n        StreamedNaturalAdmission::Admitted => Ok(true),\n        StreamedNaturalAdmission::Refused(never) => match never {},\n    }\n}\n\n/// 🚦 The result of attempting to build a streamed decoder within a funded turn.\npub enum StreamedNaturalAdmission<E> {\n    Pending,\n    Admitted,\n    Refused(E),\n}\n\n/// 🏗️ Builds a fallible stream only after its original input and frame admission have been checked.\npub fn try_admit_streamed_natural_decode<T: Send + 'static, E>(\n    bytes: &mut Option<Vec<u8>>, paged: &mut Option<NaturalFilePagedSource>, contract: semio_framework::ToolExecutionContract,\n    stream: impl FnOnce() -> Result<Box<dyn NaturalFileStream<T>>, E>, receiving: &mut Option<NaturalFileDecodeOwner<T>>,\n    context: &mut semio_framework_job::StepContext<'_>,\n) -> Result<StreamedNaturalAdmission<E>, semio_framework_job::OriginalTurnFailure> {\n    use semio_framework_value::ValueRefusalKind;"
  ],
  [
    "        return Ok(true);\n    }\n    let missing = || ValueError::literal(ValueRefusalKind::InvalidValue, \"missing original natural-file source\");",
    "        return Ok(StreamedNaturalAdmission::Admitted);\n    }\n    let missing = || ValueError::literal(ValueRefusalKind::InvalidValue, \"missing original natural-file source\");"
  ],
  [
    "        return Ok(false);\n    }\n    *receiving = Some(NaturalFileDecodeOwner::Controlled(Box::new(StreamedNaturalDecodeCursor::new(bytes.take(), paged.take(), length, contract, stream()))));\n    context.consume_fuel(1);\n    context.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, retained_capacity_bytes: capacity, ..Default::default() })?;\n    Ok(true)\n}",
    "        return Ok(StreamedNaturalAdmission::Pending);\n    }\n    context.consume_fuel(1);\n    let stream = match stream() {\n        Ok(stream) => stream,\n        Err(error) => return Ok(StreamedNaturalAdmission::Refused(error)),\n    };\n    context.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, retained_capacity_bytes: capacity, ..Default::default() })?;\n    *receiving = Some(NaturalFileDecodeOwner::Controlled(Box::new(StreamedNaturalDecodeCursor::new(bytes.take(), paged.take(), length, contract, stream))));\n    Ok(StreamedNaturalAdmission::Admitted)\n}"
  ]
];
const action = [
  "            let args = match job.action_args.as_deref() {\n                Some(bytes) if !bytes.is_empty() => store::pack_rt::decode_wire_value(bytes).map(Some)\n                    .map_err(|error| (format!(\"{error:?}\"), NaturalFileNotice::new(\"file-import.arguments\", Severity::Error))),\n                _ => Ok(None),\n            };\n            match args.and_then(|args| E::file_action_stream(&job.port, args.as_ref(), &request.snapshot).map_err(|error| (error.to_string(), NaturalFileNotice::refusal(&error)))) {\n                Ok(mut stream) => {\n                    if let Some(extent) = request.extent { stream.measured(extent); }\n                    if semio_plugin_decl_app::admit_streamed_natural_decode(&mut job.pending_bytes, &mut job.pending_paged, job.contract, move || stream, &mut job.action_decoder, cx)? {\n                        job.action_args = None;\n                    }\n                }\n                Err((detail, notice)) => {\n                    job.action_args = None;\n                    job.refuse(&detail, notice);\n                }\n            }",
  "            use semio_plugin_decl_app::{StreamedNaturalAdmission, try_admit_streamed_natural_decode};\n            let port = &job.port;\n            let build = || {\n                let args = if bytes.is_empty() {\n                    None\n                } else {\n                    Some(store::pack_rt::decode_wire_value(bytes)\n                        .map_err(|error| (format!(\"{error:?}\"), NaturalFileNotice::new(\"file-import.arguments\", Severity::Error)))?)\n                };\n                let mut stream = E::file_action_stream(port, args.as_ref(), &request.snapshot)\n                    .map_err(|error| (error.to_string(), NaturalFileNotice::refusal(&error)))?;\n                if let Some(extent) = request.extent { stream.measured(extent); }\n                Ok::<_, (String, NaturalFileNotice)>(stream)\n            };\n            match try_admit_streamed_natural_decode(&mut job.pending_bytes, &mut job.pending_paged, job.contract, build, &mut job.action_decoder, cx)? {\n                StreamedNaturalAdmission::Pending => {}\n                StreamedNaturalAdmission::Admitted => job.action_args = None,\n                StreamedNaturalAdmission::Refused((detail, notice)) => {\n                    job.action_args = None;\n                    job.refuse(&detail, notice);\n                }\n            }"
];
const test = "\n#[test]\nfn the_fallible_stream_builder_only_runs_in_a_funded_turn() {\n    let contract = semio_framework::ToolExecutionContract::resumable(1, 8192, 4, 1024, 7500, 1, 1);\n    let mut caller = caller();\n    let mut bytes = Some(vec![7]);\n    let mut pages = None;\n    let mut receiving = None;\n    let entered = AtomicUsize::new(0);\n    let refuse = || -> Result<Box<dyn NaturalFileStream<usize>>, &str> {\n        entered.fetch_add(1, Ordering::Relaxed);\n        Err(\"original action refusal\")\n    };\n    caller.turn(grant(), |cx| {\n        let short = RetainedCloneGrant { maximum_capacity_bytes: 0, ..cx.retained_grant() };\n        cx.narrow_original_work_budget(semio_framework_job::StepBudget::new(cx.fuel_remaining(), cx.deadline_us(), short))?;\n        assert!(matches!(try_admit_streamed_natural_decode(&mut bytes, &mut pages, contract, refuse, &mut receiving, cx)?, StreamedNaturalAdmission::Pending));\n        assert_eq!(entered.load(Ordering::Relaxed), 0);\n        Ok::<(), OriginalTurnFailure>(())\n    }).unwrap();\n    caller.turn(grant(), |cx| {\n        assert!(matches!(try_admit_streamed_natural_decode(&mut bytes, &mut pages, contract, refuse, &mut receiving, cx)?, StreamedNaturalAdmission::Refused(\"original action refusal\")));\n        assert_eq!(entered.load(Ordering::Relaxed), 1);\n        assert_eq!(bytes.as_deref(), Some([7].as_slice()));\n        assert!(receiving.is_none());\n        Ok::<(), OriginalTurnFailure>(())\n    }).unwrap();\n    caller.cancel().cancel_now();\n    caller.turn(grant(), |cx| {\n        assert!(matches!(try_admit_streamed_natural_decode(&mut bytes, &mut pages, contract, refuse, &mut receiving, cx)?, StreamedNaturalAdmission::Pending));\n        assert_eq!(entered.load(Ordering::Relaxed), 1);\n        Ok::<(), OriginalTurnFailure>(())\n    }).unwrap();\n    caller.retire(grant());\n}\n";

function update(source: string, before: string, after: string) {
  const at = source.indexOf(before);
  if (at === -1 || source.indexOf(before, at + before.length) !== -1) throw new Error("Source anchor drift: " + before.split("\n")[0]);
  return source.slice(0, at) + after + source.slice(at + before.length);
}

export async function makeStage() {
  const original = await Promise.all(paths.map(path => readFile(path, "utf8")));
  const core = original[1]!.includes("pub fn try_admit_streamed_natural_decode") ? original[1]!
    : framework.reduce((source, [before, after]) => update(source, before, after), original[1]!);
  const overlay = new Map([
    [paths[0], update(original[0]!, action[0]!, action[1]!)],
    [paths[1], core],
    [paths[2], original[2]!.trimEnd() + "\n" + test],
  ]);
  return { original, overlay };
}

async function verify() {
  const { original, overlay } = await makeStage();
  const root = resolve(".");
  const Parser = (await import("web-tree-sitter")).default;
  await Parser.init();
  const parser = new Parser();
  parser.setLanguage(await Parser.Language.load("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));
  for (const [path, content] of overlay) {
    if (resolve(path).length > 256) throw new Error("Source path too long: " + path);
    const tree = parser.parse(content);
    if (tree.rootNode.hasError()) throw new Error("Rust grammar at " + path);
    tree.delete();
  }
  parser.delete();
  const cfg = ["target_arch=aarch64", "target_os=macos", "target_family=unix", "target_vendor=apple", "unix", "target_pointer_width=64", "target_endian=little", "panic=abort", "test", "debug_assertions", ..."8 16 32 64 ptr".split(" ").map(x => "target_has_atomic=" + x)];
  const read = async (path: string) => {
    const proposed = overlay.get(relative(root, path));
    if (proposed !== undefined) return Buffer.from(proposed);
    try { return await readFile(path); } catch (error) {
      if ((error as NodeJS.ErrnoException).code === "ENOENT") return null;
      throw error;
    }
  };
  for (const entry of [dirname(dirname(paths[0]!)), dirname(dirname(paths[1]!))]) {
    const inputs = await readRustSourceClosureV1([resolve(entry, "🦀️.rs")], root, cfg, read,
      {manifestDirectory: resolve(entry, "📦️packages/🦀️rust"), generated(){}, compilerGenerated(){}}, createRustSourceAnalysisV1(), false);
    const counts = rustSourceCountsV1(inputs);
    console.log(entry, counts);
    if (counts.bytes > 262144 || counts.lines > 4000 || counts.files > 32) throw new Error("Native test source admission ceiling at " + entry);
  }
  const coreOnly = process.argv.includes("--mount-core");
  const routeOnly = process.argv.includes("--mount-route");
  if (coreOnly || routeOnly) {
    if (routeOnly && original[1] !== overlay.get(paths[1])) throw new Error("Mount the reviewed declaration API before the caller");
    for (const [index, path] of paths.entries()) if (await readFile(path, "utf8") !== original[index]) throw new Error("Source changed during staging");
    const selected = [...overlay].filter(([path]) => (path === paths[1]) === coreOnly);
    for (const [path, content] of selected) await writeFile(path, content);
    for (const [path, content] of selected) if (await readFile(path, "utf8") !== content) throw new Error("Mounted source changed: " + path);
    console.log("Mounted reviewed paths", selected.length);
  }
}

if (import.meta.main) await verify();
