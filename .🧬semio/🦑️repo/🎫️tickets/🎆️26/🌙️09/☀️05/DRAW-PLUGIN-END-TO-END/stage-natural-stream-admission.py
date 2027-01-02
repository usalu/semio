"""🎟️ Stage paid construction of the mounted natural-file stream frame."""
from pathlib import Path
import difflib
import runpy

ticket = Path(__file__).parent
stream_close = runpy.run_path(str(ticket / "stage-draw-natural-stream-close.py"))
plugin = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin")
native = Path("✏️s/🔌️plugins")
subsets = "🏅️standards/🔖️1/🪆️subsets/✳️any"
bim = native / "🏙️bim/🗿️artifacts/🏢️model" / subsets / "✏️editor/🖥️play-app/🦀️.rs"
draw = native / "🖍️draw/🗿️artifacts/🖍️drawing" / subsets / "✏️editor/🖥️play-app/🦀️.rs"
energy = native / "🔋️energy/🗿️artifacts/🔋️model" / subsets / "✏️editor/🖥️editor-impl/🦀️.rs"
editor_trait = plugin / "📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs"
fixture_editor = plugin / "🧪️tests/🧬️mutation-fixtures-surface/🪟️editor-and-viewer-fixtures/🦀️.rs"
host, publish, test = (stream_close[key] for key in ("host", "publish", "test"))
assembly = {host: stream_close["updated"], publish: stream_close["publication"], test: stream_close["test_after"]}

before = {}
after = {}

def source(path):
    if path not in before:
        before[path] = assembly[path] if path in assembly else path.read_text()
        after[path] = before[path]
    return after[path]

def replace(path, old, new, count=1):
    text = source(path)
    assert text.count(old) == count, (path, old)
    after[path] = text.replace(old, new)

def insert_frame(path, action, body):
    marker = "    fn file_action_stream("
    replace(path, marker, f"    fn file_action_stream_frame_bytes({action}: &str) -> Option<usize> {{\n{body}\n    }}\n\n" + marker)

insert_frame(editor_trait, "_action", "        None")
insert_frame(fixture_editor, "_action", "        Some(std::mem::size_of::<SurfaceCountsStream>())")
insert_frame(draw, "action", """        use semio_s_artifact_draw_drawing_editor_io_commands::{document_stream, image_stream};
        match action {
            image_stream::ACTION => Some(std::mem::size_of::<image_stream::ImageStream>()),
            document_stream::ACTION => Some(std::mem::size_of::<document_stream::DocumentStream>()),
            _ => None,
        }""")
insert_frame(bim, "action", """        use semio_s_artifact_bim_model_commands::editor::bim::commands::import_issues;
        (action == import_issues::ACTION).then_some(std::mem::size_of::<import_issues::IssueStream>())""")
replace(editor_trait, "    fn file_action_stream_frame_bytes(", "    /// 📐️ Quotes the concrete parser frame for an action before creating the stream.\n    fn file_action_stream_frame_bytes(")

replace(host, "    stream: impl FnOnce() -> Box<dyn NaturalFileStream<T>>, receiving", "    stream_frame_bytes: usize, stream: impl FnOnce() -> Box<dyn NaturalFileStream<T>>, receiving")
replace(host, "try_admit_streamed_natural_decode(bytes, paged, contract, ||", "try_admit_streamed_natural_decode(bytes, paged, contract, stream_frame_bytes, ||")
replace(host, "    stream: impl FnOnce() -> Result<Box<dyn NaturalFileStream<T>>, E>, receiving", "    stream_frame_bytes: usize, stream: impl FnOnce() -> Result<Box<dyn NaturalFileStream<T>>, E>, receiving")
replace(host, """    let capacity = size_of::<StreamedNaturalDecodeCursor<T>>();
    let copy = capacity + size_of::<NaturalFileDecodeOwner<T>>();""", """    let overflow = || ValueError::literal(ValueRefusalKind::InvalidValue, "natural-file stream construction size overflow");
    let capacity = size_of::<StreamedNaturalDecodeCursor<T>>().checked_add(stream_frame_bytes).ok_or_else(overflow)?;
    let copy = capacity.checked_add(size_of::<NaturalFileDecodeOwner<T>>()).ok_or_else(overflow)?;""")
replace(host, """    if context.should_yield() || context.is_cancelled() || grant.maximum_items == 0 || grant.maximum_depth == 0 || copy > grant.maximum_copy_bytes || capacity > grant.maximum_capacity_bytes {
        return Ok(StreamedNaturalAdmission::Pending);""",
"""    if context.should_yield() || context.is_cancelled() {
        return Ok(StreamedNaturalAdmission::Pending);
    }
    context.admit_supply(RetirementDemand { copy_bytes: copy, capacity_bytes: capacity, depth: 1, ..Default::default() })?;
    if grant.maximum_items == 0 || grant.maximum_depth == 0 || copy > grant.maximum_copy_bytes || capacity > grant.maximum_capacity_bytes {
        return Ok(StreamedNaturalAdmission::Pending);""")
replace(host, """        Err(error) => return Ok(StreamedNaturalAdmission::Refused(error)),
    };
    context.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, retained_capacity_bytes: capacity, ..Default::default() })?;""",
"""        Err(error) => return Ok(StreamedNaturalAdmission::Refused(error)),
    };
    if std::mem::size_of_val(&*stream) != stream_frame_bytes {
        return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "natural-file stream frame differs from its construction quote").into());
    }
    context.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, retained_capacity_bytes: capacity, ..Default::default() })?;""")

bim_stream = "semio_s_artifact_bim_model_io::standards::v1::subsets::any::io::natural"
replace(bim, f"contract, {bim_stream}::stream, receiving, cx)", f"contract, std::mem::size_of::<{bim_stream}::IfcStream>(), {bim_stream}::stream, receiving, cx)", 2)
replace(energy, "contract, natural_file::stream, receiving, cx)", "contract, std::mem::size_of::<natural_file::ImportStream>(), natural_file::stream, receiving, cx)", 2)

p = source(publish)
start = p.index("            let args = match job.action_args.as_deref() {")
end = p.index("            return Ok(None);", start)
replace(publish, p[start:end], """            use semio_plugin_decl_app::StreamedNaturalAdmission;
            let Some(frame) = E::file_action_stream_frame_bytes(&job.port) else {
                let error = MediaError::NotImplemented;
                job.action_args = None;
                job.refuse(&error.to_string(), NaturalFileNotice::refusal(&error));
                return Ok(None);
            };
            let port = &job.port;
            let construct = || {
                let args = if bytes.is_empty() {
                    None
                } else {
                    Some(store::pack_rt::decode_wire_value(bytes)
                        .map_err(|error| (format!("{error:?}"), NaturalFileNotice::new("file-import.arguments", Severity::Error)))?)
                };
                let mut stream = E::file_action_stream(port, args.as_ref(), &request.snapshot)
                    .map_err(|error| (error.to_string(), NaturalFileNotice::refusal(&error)))?;
                if let Some(extent) = request.extent { stream.measured(extent); }
                Ok(stream)
            };
            match semio_plugin_decl_app::try_admit_streamed_natural_decode(
                &mut job.pending_bytes, &mut job.pending_paged, job.contract, frame, construct, &mut job.action_decoder, cx,
            )? {
                StreamedNaturalAdmission::Pending => {}
                StreamedNaturalAdmission::Admitted => job.action_args = None,
                StreamedNaturalAdmission::Refused((detail, notice)) => {
                    job.action_args = None;
                    job.refuse(&detail, notice);
                }
            }
""")

after[test] = source(test) + """
#[test]
fn streamed_parser_is_born_only_after_both_frames_are_funded() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🚰️streamed-decode/birth.json")).unwrap();
    let frame = size_of::<Counted>();
    let cursor = size_of::<StreamedNaturalDecodeCursor<usize>>();
    let capacity = cursor + frame;
    let copy = capacity + size_of::<NaturalFileDecodeOwner<usize>>();
    let input = law["input"].as_u64().unwrap() as usize;
    let contract = semio_framework::ToolExecutionContract::resumable(1, 8_192, input as u64, 1 << 25, 7_500, 1, 1);
    let mut caller = caller();
    for row in law["cases"].as_array().unwrap() {
        let missing_capacity = row["missingCapacity"].as_u64().unwrap() as usize;
        let missing_copy = row["missingCopy"].as_u64().unwrap() as usize;
        let turn_grant = RetainedCloneGrant {
            maximum_capacity_bytes: capacity - missing_capacity,
            maximum_copy_bytes: copy - missing_copy,
            ..grant()
        };
        let success = row["admitted"].as_bool().unwrap();
        let mut constructed = 0;
        let mut bytes = Some(vec![7; input]);
        let mut receiving = None;
        caller.turn(grant(), |cx| {
            cx.narrow_original_work_budget(semio_framework_job::StepBudget::new(cx.fuel_remaining(), cx.deadline_us(), turn_grant))?;
            let result = admit_streamed_natural_decode(
                &mut bytes, &mut None, contract, frame,
                || {
                    constructed += 1;
                    Box::new(Counted(Arc::new(AtomicUsize::new(0)), 1))
                },
                &mut receiving, cx,
            )?;
            assert_eq!(result, success);
            Ok::<(), OriginalTurnFailure>(())
        }).unwrap();
        assert_eq!(constructed, row["factoryCalls"].as_u64().unwrap() as usize);
        assert_eq!(receiving.is_some(), success);
        assert_eq!(bytes.as_ref().map(Vec::len), (!success).then_some(input));
    }
    caller.retire(grant());
}
"""
fixture = host.parent / "🧫️fixtures/🚰️streamed-decode/birth.json"
after[fixture] = '''{
  "input": 32,
  "cases": [
    { "missingCapacity": 1, "missingCopy": 0, "factoryCalls": 0, "admitted": false },
    { "missingCapacity": 0, "missingCopy": 1, "factoryCalls": 0, "admitted": false },
    { "missingCapacity": 0, "missingCopy": 0, "factoryCalls": 1, "admitted": true }
  ]
}
'''
diffs = []
for path, candidate in after.items():
    baseline = before.get(path, "")
    diffs.extend(difflib.unified_diff(
        baseline.splitlines(keepends=True), candidate.splitlines(keepends=True),
        fromfile=f"a/{path}" if path in before else "/dev/null", tofile=f"b/{path}",
    ))
(ticket / "natural-stream-admission-staged.patch").write_text("".join(diffs))
print(f"Staged parser frame construction and funding tests across {len(after)} files")
