"""🧪 Link the retrying native worker to the real prepared crate and worker pool."""
from hashlib import sha256
from pathlib import Path
from tempfile import TemporaryDirectory
from zipfile import ZipFile
import subprocess
import sys

ticket=Path(__file__).parent
out=ticket/'🗑️generated'
archive=out/'wgpu-canvas-native-raster-retry-dec13.zip'
assert sha256(archive.read_bytes()).hexdigest()=='ba84295a8f04f38dc9bf68e7a351ca35c1c4aae828e76af4dd1f23bebab04ffa'
with ZipFile(archive) as staged:
    path,=(n for n in staged.namelist() if n.endswith('🪢️native-raster/🦀️.rs'))
    worker=staged.read(path)
with TemporaryDirectory(prefix='rr-',dir=out) as folder:
    scratch=Path(folder)
    module=scratch/'native.rs'
    module.write_bytes(worker)
    source=(out/'canvas-native-real-prepared-test-entry.rs').read_text()
    old='canvas-native-raster-integrated-dec13.rs'
    assert source.count(old)==1
    source=source.replace((out/old).as_posix(),module.as_posix())
    fixture=out/'canvas-native-real-prepared-tests.rs'
    test=fixture.read_text()
    anchor="fn paid_fixed_hook_transfers_exact_canvas_frame_and_closes_seat()"
    start=test.index(anchor)
    insertion=test.index(" let mut parked=None;",start)
    rolled="let mut frame=Some(crate::native::CanvasSourceWorker{child,input,storage:None});"
    old=test.index(rolled,insertion)
    assert old-insertion<750
    test=test[:insertion]+''' let mut frame=crate::native::CanvasSourceWorker{child,input,storage:None};
 let no_capacity=RetainedCloneGrant{maximum_capacity_bytes:0,..grant()};
 caller.turn(no_capacity,|cx|{
     assert!(matches!(frame.allocate_and_install(cx,no_capacity)?,crate::native::CanvasSourceWorkerStep::Pending));
     assert_eq!(frame.storage.as_ref().expect("private retry owner").capacity(),0);
     Ok::<_,OriginalTurnFailure>(())
 }).unwrap();
'''+test[insertion:old]+"let mut frame=Some(frame);"+test[old+len(rolled):]
    cases=scratch/'cases.rs'
    cases.write_text(test)
    assert source.count(fixture.as_posix())==1
    source=source.replace(fixture.as_posix(),cases.as_posix())
    response=(out/'canvas-native-real-ledger-test.rsp').read_text()
    paths='canvas-native-bin-boundary/libsemio_framework_io_binary_source.'
    assert response.count(paths)==2
    response=response.replace(paths,'canvas-binary-retry-boundary/libsemio_framework_io_binary_source.')
    rsp=scratch/'args.rsp'
    rsp.write_text(response)
    binary=scratch/('worker.exe' if sys.platform=='win32' else 'worker')
    subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','--test','-A','warnings',
                    '@'+str(rsp),'-','-o',str(binary)],input=source,text=True,check=True)
    subprocess.run([str(binary),'--nocapture','--test-threads=1','integrated_test'],check=True)
