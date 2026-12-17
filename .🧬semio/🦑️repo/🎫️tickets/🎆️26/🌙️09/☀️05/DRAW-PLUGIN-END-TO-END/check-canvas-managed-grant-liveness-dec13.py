"""🔍 Check the new Canvas credits with an independent fixture and the real original Job caller."""
import csv
import os
from pathlib import Path
import shutil
import sqlite3
import subprocess
import sys
from zipfile import ZipFile

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
baseline = "--baseline" in sys.argv
name = "wgpu-mounted-canvas-raster-order-and-cleanup-dec13" if baseline else "wgpu-mounted-canvas-managed-grant-liveness-dec13"
with ZipFile(generated / (name + ".zip")) as source:
    names = source.namelist()
    entry, = (path for path in names if path.endswith("📄️retained-document-consumer/🦀️.rs"))
    code = source.read(entry).decode()
    start = code.index("pub fn partition_canvas_frame_grant(")
    end = code.index('#[cfg(not(target_arch="wasm32"))]', code.index("impl CanvasFrameDecoderOwner", start))
    helpers = code[start:end]
    if not baseline:
        assert 'if matches!(cursor.native_frame_paint, Some(semio_ui_wgpu_engine_surface::UiFrameStep::Pending))' in code
        assert 'engine.paint_frame_progress(window_id) == progress_before' in code
        assert code.count("cursor.native_favor_frame = !favor;") == 1

with (ticket / "canvas-managed-grant-liveness-dec13.csv").open() as file:
    rows = list(csv.DictReader(file))
db = sqlite3.connect(":memory:")
axes = "maximum_items maximum_copy_bytes maximum_capacity_bytes maximum_release_bytes maximum_depth".split()
def grant(values):
    return "G{"+",".join(f"{key}:{value}" for key,value in zip(axes,values,strict=True))+"}"

cases = []
for r in rows:
    assert None not in r,r
    case,*values = r.values()
    total = tuple(map(int,values[:5]))
    quote = tuple(map(int,values[5:10]))
    favor = int(values[10])
    fields = list(zip(total,quote,strict=True))
    fits = all(db.execute("select ? >= ?",field).fetchone()[0] for field in fields)
    if fits:
        splits = [db.execute("select case when ? then ? else ? end, case when ? then 0 else ? - ? end",
                             (favor,t,q,favor,t,q)).fetchone() for t,q in fields[:4]]
        frame,producer = (tuple(vector)+(total[4],) for vector in zip(*splits,strict=True))
        assert tuple(map(int,values[11:])) == frame+producer,case
        expected = f"Some(({grant(frame)},{grant(producer)}))"
    else:
        assert all(not value for value in values[11:]),case
        expected = "None"
    cases.append(f'assert_eq!(partition_canvas_frame_grant({grant(total)},{grant(quote)},{str(bool(favor)).lower()}),{expected},"{case}");')

rust = """
mod semio_framework_job {
    pub use semio_framework_job_context::*;
    pub use semio_framework_job_testing_caller::OriginalJobFixtureCaller;
}
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, RetainedCloneGrant as G, RetainedCloneProgress};
""" + helpers + """
const STOCK:G=G{maximum_items:1<<20,maximum_copy_bytes:1<<26,maximum_capacity_bytes:1<<26,maximum_release_bytes:1<<26,maximum_depth:128};
const SMALL:G=G{maximum_items:5,maximum_copy_bytes:4096,maximum_capacity_bytes:4096,maximum_release_bytes:4096,maximum_depth:8};

#[test]
fn same_source_loan_can_run_large_producer_and_frame_steps() {
    let mut job=OriginalJobFixtureCaller::admit(OperationId(941),Generation(9),STOCK,||Some(0),u64::MAX,1<<22);
    job.retain_dispatch().unwrap();
    job.birth_returns(STOCK);
    let mut decoder=CanvasFrameDecoderOwner::default();
    job.turn(STOCK,|cx|{assert!(decoder.admit_on_step(cx)?);Ok(())}).unwrap();
    for favor in [false,true] {
        let (producer_advanced,frame_advanced)=job.turn(SMALL,|cx|{
            let before=cx.retained_progress();
            let (owner,scope_refusal,receipt_refusal)=decoder.parts_mut().unwrap();
            let mut output=None;
            let mut failure=None;
            let mut producer_advanced=false;
            let outcome=run_partitioned_canvas_frame_into(cx,G::default(),favor,&mut output,&mut failure,
                |loan,frame,output|{
                    let requested=loan.retained_grant();
                    let (result,producer_before,producer_after)=loan.lend_same_source_decoder_turn(owner,requested,scope_refusal,receipt_refusal,|child|{
                        if child.retained_grant().maximum_items < 3 {return Ok(false)}
                        for _ in 0..3 {assert!(child.charge_retained_item(9,0,0)?);}
                        Ok(true)
                    })?;
                    producer_advanced=result?;
                    assert_eq!(producer_after.copied_items-producer_before.copied_items,if producer_advanced {3} else {0});
                    *output=Some(if frame.maximum_items>=3 {
                        RetainedCloneProgress{copied_items:3,copied_bytes:27,..Default::default()}
                    } else {RetainedCloneProgress::default()});
                    Ok(())
                })?;
            assert_eq!(outcome,CanvasPartitionedFrameTurn::Complete);
            assert!(scope_refusal.is_none() && receipt_refusal.is_none() && failure.is_none());
            let frame=output.unwrap();
            cx.consume_retained(frame)?;
            assert_eq!(cx.retained_progress().copied_items-before.copied_items,
                1+usize::from(producer_advanced)*3+frame.copied_items);
            Ok((producer_advanced,frame.copied_items!=0))
        }).unwrap();
        assert_eq!((producer_advanced,frame_advanced),(!favor,favor));
    }
    for _ in 0..10000 {
        if decoder.terminal_is_empty(){break}
        job.turn(STOCK,|cx|cx.with_original_retirement(|cx|{decoder.close_original_step(cx)?;Ok(())})).unwrap();
    }
    assert!(decoder.terminal_is_empty());
    job.retire(STOCK);
}

#[test]
fn language_neutral_partitions() {
""" + "\n".join(cases) + "\n}"
runner = ticket / "check-canvas-source-succession-held-linked-dec13.py"
linked_script = runner.read_text()
link_input = '(ticket/"check-canvas-source-succession-held-dec13.rs").read_text()'
assert linked_script.count(link_input) == 1
linked_script = linked_script.replace(link_input,"test_code")
value_dependencies = linked_script[linked_script.index('            digest=known["semio_framework_value"]'):linked_script.index('        subprocess.run(rust+["--edition=2021","--test"')]
assert linked_script.count(value_dependencies) == 1
linked_script = linked_script.replace(value_dependencies,"")
link_point = '        subprocess.run(rust+["--edition=2021","--test"'
linked_script = linked_script.replace(link_point,"\n".join(line[4:] for line in value_dependencies.splitlines())+"\n"+link_point)
arguments = sys.argv
try:
    sys.argv = [str(runner),name,"--link-caller"]
    exec(compile(linked_script,str(runner),"exec"),{"__file__":str(runner),"test_code":rust})
finally:
    sys.argv = arguments

rustc = shutil.which("rustc") or str(Path.home() / ".cargo/bin/rustc")
rust_sources = [path for path in names if path.endswith(".rs")]
with ZipFile(generated / (name + ".zip")) as source:
    for path in rust_sources:
        result = subprocess.run([rustc,"--edition=2021","--crate-type=lib","-Zunpretty=ast-tree","-"],
                                input=source.read(path),stdout=subprocess.DEVNULL,stderr=subprocess.PIPE,
                                env={**os.environ,"RUSTC_BOOTSTRAP":"1"})
        assert result.returncode == 0,(path,result.stderr.decode())
print(f"{len(rows)} Rust/SQLite vectors matched, {len(rust_sources)} Rust sources parsed")
