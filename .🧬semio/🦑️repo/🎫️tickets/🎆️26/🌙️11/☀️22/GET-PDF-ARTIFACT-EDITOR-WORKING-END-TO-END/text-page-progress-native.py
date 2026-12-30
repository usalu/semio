from pathlib import Path
import json,struct,subprocess,sys,tempfile,re
root=Path(__file__).parent;candidate='--candidate' in sys.argv
base=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/📤️export/🦀️.rs');contract=Path('🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🔖️checkpoint-and-work-contract/🦀️.rs');staged=root/'🗑️generated'/'text-page-progress'
pdf=(staged/'export.rs' if candidate else base).read_text();wire=(staged/'contract.rs' if candidate else contract).read_text();types=wire[wire.index('/// 📊️ A semantic stage'):wire.index('pub enum ArtifactCommandWorkStep')];text=re.search(r'^struct TextExport \{[\s\S]+?^impl TextExport \{[\s\S]+?^\}',pdf,re.M)[0];producer=re.search(r'^    fn page_progress\([\s\S]+?^    \}',pdf,re.M)[0]
start=pdf.index('if let Some(text) = self.text.as_mut()');end=pdf.index('        if let Some((svg, bundle))',start);branch=pdf[start:end]
step_start=pdf.rfind('fn step(',0,start);cancel=pdf.index('if cx.is_cancelled()',step_start);assert cancel<start
pack=lambda phase,done,total:list(struct.pack('<4sB3sII',b'SPG1',phase,b'\0'*3,done,total));law=json.loads((root/'text-page-progress-cases.json').read_text());rows=[]
for case in law['wire']:
 expected='Some(['+', '.join(map(str,pack(case['phase'],case['completed'],case['total'])))+'])' if case['accepted'] else 'None';rows.append('assert_eq!(ArtifactPageProgress{phase:ArtifactPageProgressPhase::Extract,completed_pages:'+str(case['completed'])+',total_pages:'+str(case['total'])+'}.to_wire(),'+expected+');')
driver='\n'.join(l for l in (root/'text-page-progress-native.rs').read_text().splitlines() if not l.startswith('//!'));driver=driver.replace('// @TEXT@',text).replace('// @PRODUCER@',producer).replace('// @TEXT_BRANCH@',branch).replace('WIRE_ROWS','\n'.join(rows))
for n in range(3):driver=driver.replace('FRAME_'+str(n),'['+', '.join(map(str,pack(4,n,3)))+']')
driver=driver.replace('PACKAGE_FRAME','['+', '.join(map(str,pack(3,3,3)))+']')
driver=driver.replace('PNG_RENDER','['+', '.join(map(str,pack(1,0,2)))+']').replace('SVG_PACKAGE','['+', '.join(map(str,pack(3,2,2)))+']')
with tempfile.TemporaryDirectory(prefix='text-progress-native-',dir=root/'🗑️generated') as d:
    d=Path(d);file=d/'main.rs';exe=d/('test.exe' if sys.platform=='win32' else 'test')
    file.write_text(types+'\n'+driver)
    cmd=['rustup','run','nightly-2026-07-20','rustc','--edition=2021','-A','warnings',str(file)]
    subprocess.run(cmd+['-o',str(exe)],check=True)
    native=subprocess.check_output([str(exe)],text=True)
    print(native.strip())
    subprocess.run(cmd+['--target','wasm32-wasip2','--crate-type=lib','--emit=metadata','-o',str(d/'test.rmeta')],check=True)
    if '--wasi' in sys.argv:
        runner=Path('node_modules/@bytecodealliance/jco/dist/jco.js').resolve();assert runner.is_file()
        component=d/'probe.wasm';generated=d/'jco';generated.mkdir()
        subprocess.run(cmd+['--target','wasm32-wasip2','-o',str(component)],check=True,timeout=60)
        wasi=subprocess.check_output(['node',str(runner),'run',str(component),'--jco-dir',str(generated)],text=True,timeout=90)
        assert wasi==native,wasi
        print('actual WASI matched native frame and retained Text transitions')
print('exact selected Rust frame, text iterator and exporter progress controls passed')
