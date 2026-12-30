from pathlib import Path
import subprocess
import sys

ticket = Path(__file__).parent
live = Path(sys.argv[1]).read_text()
scratch = ticket / '🗑️generated' / 'pdf-pen-owned'
scratch.mkdir(exist_ok=True)
baseline = scratch / 'baseline.rs'

def extract(text):
    left = text.index('struct Pen {')
    right = text.index('/// 🎭️ The coverage', left)
    span = text[left:right]
    start = span.index('    fn of(')
    end = span.index('    /// ✂', start)
    span = span[:start] + span[end:]
    return span

def stage(text):
    start = text.index('        if self.dash.is_empty() {', text.index('    fn runs('))
    end = text.index('        let total: f64', start)
    text = text[:start] + text[end:]
    start = text.index('    fn outline(')
    end = text.index('    /// 🪟', start)
    old = text[start:end]
    inline = old[old.index('                points.dedup_by'):old.index('            }\n        }\n        Ok(found)')]
    inline = inline.replace('if points.len() < 2 { continue; }','if points.len() < 2 { return; }').replace('                let around = closed && self.dash.is_empty();\n','').replace('&mut found','found')
    inline = '\n'.join(line[8:] for line in inline.splitlines()) + '\n'
    replacement = """    fn outline(&self, contours: Vec<Contour>, visible: [f64; 4]) -> Result<Vec<Contour>, PageRasterError> {
        let mut found = Vec::new();
        for contour in contours {
            if !self.contour_intersects(&contour, visible) { continue; }
            if self.dash.is_empty() {
                let closed = contour.len() > 2 && contour.first() == contour.last();
                self.outline_run(contour, closed, &mut found);
            } else {
                for run in self.runs(&contour)? {
                    self.outline_run(run, false, &mut found);
                }
            }
        }
        Ok(found)
    }

    /// 🖌️ Draws quads, joins, and caps from one owned run in winding order.
    fn outline_run(&self, mut points: Contour, around: bool, found: &mut Vec<Contour>) {
""" + inline + """    }

"""
    text = text[:start] + replacement + text[end:]
    old_call = '.outline(&shape, visible)?'
    assert text.count(old_call) == 1
    return text.replace(old_call,'.outline(shape, visible)?')

mode = sys.argv[2]
if mode == '--capture':
    baseline.write_text(extract(live))
    sys.exit(0)
if mode == '--stage':
    (scratch / 'candidate.rs').write_text(stage(live))
    live = stage(live)
source = (ticket / 'pdf-pen-owned-probe.rs').read_text()
candidate = extract(live)
if 'contours: Vec<Contour>' in candidate:
    post = 'pen.outline(points, VISIBLE)'
    hidden = 'pen.outline(points, HIDDEN)'
else:
    post = 'pen.outline(&points, VISIBLE)'
    hidden = 'pen.outline(&points, HIDDEN)'
source = source.replace('OWNED_OUTLINE', post).replace('HIDDEN_OUTLINE', hidden)
code = scratch / 'proof.rs'
code.write_text(source + '\nmod old { use super::*;\n' + baseline.read_text().replace('struct Pen', 'pub struct Pen').replace('    fn outline(', '    pub fn outline(').replace('    half:', '    pub half:').replace('    cap:', '    pub cap:').replace('    join:', '    pub join:').replace('    miter_limit:', '    pub miter_limit:').replace('    dash:', '    pub dash:').replace('    phase:', '    pub phase:') + '\n}\n' + candidate)
wasm = '--wasi' in sys.argv
output = scratch / ('proof.wasm' if wasm else 'proof')
cmd = ['rustup','run','nightly-2026-07-20','rustc','--edition=2024','-C','opt-level=1',str(code),'-o',str(output)]
if wasm:
    cmd.extend(['--target','wasm32-wasip2'])
subprocess.run(cmd, check=True)
if wasm:
    subprocess.run(['node','node_modules/@bytecodealliance/jco/dist/jco.js','run',str(output),'--jco-dir',str(scratch/'jco')],check=True)
else:
    subprocess.run([str(output)],check=True)
