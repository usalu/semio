from pathlib import Path
from zipfile import ZipFile
import sqlite3,subprocess

ticket=Path(__file__).resolve().parent
with ZipFile(ticket/'🗑️generated/wgpu-canvas-frame-replay-receipt-dec13.zip') as archive:
    paths=[n for n in archive.namelist() if n.endswith('.rs')]
    sources=[archive.read(n).decode() for n in paths]
    assert len(sources)==3
    for source in sources:
        subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','-Zparse-crate-root-only','-'],input=source,text=True,check=True)
    consumer=next(s for s in sources if 'pub struct UiDocumentFrameCursor' in s)
    transaction=next(s for s in sources if 'pub fn step(&mut self, runtime:' in s)
    frame=next(s for s in sources if 'impl FrameBuildCursor' in s)
    assert consumer.endswith((ticket/'canvas-frame-replay-receipt-dec13.rs').read_text())
    assert 'fn managed_canvas_paint_loan_enabled()->bool{false}' in consumer
    assert 'native_frame_receipt_attempted' not in consumer
    assert consumer.index('*frame_receipt=Some(receipt)')<consumer.index('.record(receipt)',consumer.index('*frame_receipt=Some(receipt)'))
    i=transaction.index('pub fn step(&mut self, runtime:')
    assert transaction.index('advance_canvas_frame_receipt(context,false)',i)<transaction.index('transfer_frame_input_action(',i)
    assert transaction.index('if !context.is_cancelled() && !context.deadline_exceeded()',i)<transaction.index('advance_canvas_frame_receipt(context,false)',i)
    i=frame.index('    fn close_original_step(',frame.index('impl FrameBuildCursor'))
    assert frame.index('advance_canvas_frame_receipt(cx,true)',i)<frame.index('if cx.should_yield()',i)
with sqlite3.connect(':memory:') as db:
    for cancelled in (0,1):
        for deadline in (0,1):
            assert db.execute('select not ? and not ?',(cancelled,deadline)).fetchone()[0]==int(not(cancelled or deadline))
original=ticket/'check-canvas-job-receipt-dec13.py'
script=original.read_text()
needle='body+="\\nimpl Budget {\\n"+staged_budget[start:end].replace("self.spent=state.spent", "self.state.spent=state.spent")+"\\n}\\n"'
assert script.count(needle)==1
extra=(ticket/'canvas-frame-replay-receipt-dec13.rs').read_text().replace('semio_framework_job::','crate::')
extra+='\n'+(ticket/'check-canvas-frame-replay-receipt-dec13.rs').read_text()
script=script.replace(needle,needle+'\nbody+="\\n"+extra',1)
script=script.replace('name=sys.argv[1] if len(sys.argv)>1 else "wgpu-canvas-job-receipt-dec13"','name="wgpu-canvas-job-receipt-dec13r3"',1)
exec(compile(script,str(original),'exec'),{'__file__':str(original),'extra':extra})
