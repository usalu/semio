"""🧪 Exercise the group bundle and frame cut with exact staged source."""

import hashlib
import pathlib
import subprocess
import sys
import zipfile

ticket = pathlib.Path(__file__).resolve().parent
generated = ticket / '🗑️generated'
out = generated / 'wag'
out.mkdir(exist_ok=True)
with zipfile.ZipFile(generated / 'wgpu-attachment-memory-dec13.zip') as archive:
    source = ''
    for name, end in [('attachment_memory', '/🎟️attachment-memory/🦀️.rs'), ('attachment_memory_lease', '/🎟️attachment-memory/🧷️lease.rs')]:
        path, = [item for item in archive.namelist() if item.endswith(end)]
        source += f'mod {name} {{\n{archive.read(path).decode()}\n}}\n'
with zipfile.ZipFile(generated / 'wgpu-prepared-group-builder-dec13.zip') as archive:
    path, = [item for item in archive.namelist() if '/🧮group-measure/' in item]
    body = archive.read(path).decode()
    source += f'mod semio_ui_prepared {{\n{body}\npub use Demand as PreparedGroupDemand;\n}}\n'
base = (ticket / 'check-wgpu-attachment-memory-dec13.rs').read_text().split('#[test]', 1)[0]
source += base.replace('Arc, Barrier, Mutex', 'Arc, Mutex').replace('    queue: Queue,', '    queue: Queue,\n    allocations: AtomicUsize,').replace('queue: Queue::default(),', 'queue: Queue::default(), allocations: AtomicUsize::default(),')
body = (ticket / 'wgpu-group-attachments-dec13.rs').read_text().replace('use super::gpu_device;', 'use super::{gpu_device, semio_ui_prepared};')
source += f'mod attachments {{\n{body}\n}}\n'
source += (ticket / 'check-wgpu-group-attachments-dec13.rs').read_text()
with zipfile.ZipFile(generated / 'wgpu-group-cut-frame-ingress-reconciled-dec13.zip') as archive:
    path, = [item for item in archive.namelist() if '/🧾️frame-build/' in item]
    body = archive.read(path).decode()
    cut = body[body.index('        let prepared = match group_cut {'):body.index('        let (job, job_rejected) = match prepared')]
    path, = [item for item in archive.namelist() if '/🧵️frame-job/' in item]
    job = archive.read(path).decode()
    assert job.count('job.group_cut = group_cut;') == 1
    assert job.count('frame.into_preparation(self.group_cut)') == 2
    path, = [item for item in archive.namelist() if '/🔬️wgpu-frame-job-unit/' in item]
    assert 'run_frame_owner_turn(context,1,' in archive.read(path).decode()
source += '''
mod ingress {
    mod semio_ui_prepared {
        pub struct PreparedRenderJob;
        impl PreparedRenderJob {
            pub fn try_new(input: Box<u64>) -> (Box<u64>, Option<u64>) { (input, None) }
            pub fn try_new_with_group_cut(input: Box<u64>, cut: u64) -> (Box<u64>, Option<u64>) { (input, Some(cut)) }
        }
    }
    fn forward(input: Box<u64>, group_cut: Option<u64>) -> (Box<u64>, Option<u64>) {
''' + cut + '''
        prepared
    }
    #[test]
    fn both_paths_forward_the_same_owned_input() {
        for cut in [None, Some(99)] {
            let input = Box::new(47);
            let address = std::ptr::from_ref(input.as_ref());
            let (output, received) = forward(input, cut);
            assert_eq!(std::ptr::from_ref(output.as_ref()), address);
            assert_eq!(received, cut);
        }
    }
}
'''
binary = out / ('w.exe' if sys.platform == 'win32' else 'w')
subprocess.run(['repo', 'tools', 'exec', '--light', 'rustc', '--',
                '--edition=2024', '--test', '-A', 'dead_code', '-', '-o', str(binary)],
               input=source, text=True, check=True)
try:
    subprocess.run([str(binary), '--nocapture'], check=True)
finally:
    binary.unlink(missing_ok=True)
    out.rmdir()
print('group bundle and ingress harness SHA-256', hashlib.sha256(source.encode()).hexdigest())
