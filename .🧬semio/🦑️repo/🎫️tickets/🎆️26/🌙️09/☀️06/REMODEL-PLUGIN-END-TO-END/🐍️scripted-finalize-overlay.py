"""🧪️ Test overlay on the frozen remodel copy: a tool run that emits SEMIO_SCRIPTED_RUN=ops,leaves,bytes append-content ops without reconstructing, plus its finalize test. Never applied to the live tree; the next build's sync removes it."""

import pathlib
import sys

root = pathlib.Path(sys.argv[1]) / "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any"


def edit(path, old, new):
    text = path.read_bytes().decode()
    newline = "\r\n" if "\r\n" in text else "\n"
    old, new = old.replace("\n", newline), new.replace("\n", newline)
    assert text.count(old) == 1, (path.name, old[:80], text.count(old))
    path.write_bytes(text.replace(old, new).encode())


job = root / "✏️editor/🧵️reconstruction-session/🏃️run-job/🦀️.rs"
edit(job, "    Products(Box<ProductPreparation>),\n    Settled,\n}", "    Products(Box<ProductPreparation>),\n    Scripted { next: usize, ops: usize, leaves: usize, bytes: usize },\n    Settled,\n}")
edit(job, "            RunPhase::Ingest { .. } => self.advance_ingest(),\n", "            RunPhase::Ingest { .. } => self.advance_ingest(),\n            RunPhase::Scripted { next, ops, leaves, bytes } => self.advance_scripted(next, ops, leaves, bytes),\n")
edit(job, "    fn advance_ingest(&mut self) -> Result<bool, &'static str> {", """    pub fn scripted(mut self, ops: usize, leaves: usize, bytes: usize) -> Self {
        self.phase = RunPhase::Scripted { next: 0, ops, leaves, bytes };
        self
    }

    fn advance_scripted(&mut self, next: usize, ops: usize, leaves: usize, bytes: usize) -> Result<bool, &'static str> {
        if next == ops {
            self.finish();
            return Ok(true);
        }
        self.phase = RunPhase::Scripted { next: next + 1, ops, leaves, bytes };
        let chunks = (0..leaves).map(|leaf| ByteBuffer((0..bytes).map(|at| (at * 131 + leaf * 17 + next * 29) as u8).collect())).collect();
        let op: RemodelingMutation = append_content::append_content(AppendContent { content_id: format!("scripted-{next}"), kind: RemodelingContentKind::Sparse, mime: None, width: 0, height: 0, first: 0, chunks });
        self.append(&op)?;
        self.owed.push_back(Owed::Checkpoint);
        Ok(true)
    }

    fn advance_ingest(&mut self) -> Result<bool, &'static str> {""")
edit(job, "RunPhase::Products(_) | RunPhase::Settled =>", "RunPhase::Products(_) | RunPhase::Scripted { .. } | RunPhase::Settled =>")
editor = root / "✏️editor/🎛️artifact-editor/🦀️.rs"
edit(editor, "            ToolRunJobPurpose::Run => Box::new(ReconstructionRunJob::new(request.identity, request.snapshot, request.checkpoint, provisional)),\n", """            ToolRunJobPurpose::Run => {
                let job = ReconstructionRunJob::new(request.identity, request.snapshot, request.checkpoint, provisional);
                match std::env::var("SEMIO_SCRIPTED_RUN") {
                    Ok(script) => {
                        let parts: Vec<usize> = script.split(',').filter_map(|part| part.parse().ok()).collect();
                        Box::new(job.scripted(parts[0], parts[1], parts[2]))
                    }
                    Err(_) => Box::new(job),
                }
            }
""")
test = root / "📚️examples/🛰️synthetic-orbit/🧪️tests/🧩️example/🦀️.rs"
with test.open("a") as out:
    out.write("""
#[semio_framework_async_macros::async_test]
async fn scripted_run_finalizes() {
    let script = std::env::var("SEMIO_SCRIPTED_RUN").expect("SEMIO_SCRIPTED_RUN=ops,leaves,bytes");
    let mut app = app_with_registry().await;
    start_reconstruction(&mut app).await;
    let complete = pump_run(&mut app, "the run rests", |run| matches!(run.state.wire_name(), "complete" | "faulted")).await;
    assert_eq!(complete.state.wire_name(), "complete", "{script}: {complete:?}");
    let arguments = run_arguments(&mut app).await;
    let started = std::time::Instant::now();
    run_action(&mut app, semio_framework_tool_run::TOOL_RUN_FINALIZE_ACTION_ID, arguments).await;
    pump_run(&mut app, "finalize settles", |run| run.state.wire_name() == "finalized").await;
    settle(&mut app, "the finalize publication").await;
    eprintln!("scripted {script} finalized in {:?}", started.elapsed());
    close(app);
}
""")
