from pathlib import Path
from tempfile import TemporaryDirectory
import json, os, shutil, subprocess
root=Path.cwd()
engine=root/'🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine'
path=next(engine.rglob('🛰️background-settle/custody.rs'))
source=path.read_text().split('#[cfg(test)]\n#[path = "custody-tests.rs"]')[0]
window=path.with_name('window-custody.rs').read_text().split('#[cfg(test)]\n#[path = "window-tests.rs"]')[0]
cases=json.loads(path.with_name('custody-cases.json').read_text())
rust='''\n#[test] fn neutral_cases() {\n'''
for case in cases:
    kind=case['terminal']; expected=str(case['expected']).lower()
    rust+='''{ let owner=std::sync::Arc::new(()); let mut c=OperationCustody::default(); assert!(c.activate(7,&owner,"app")); '''
    if kind=='before': rust+='c.terminal(7,42,3); '
    rust+='assert!(c.birth(7,&owner,"app",42,3)); '
    if kind=='after': rust+='c.terminal(7,42,3); '
    if kind=='foreign': rust+='c.terminal(8,42,3); '
    if kind=='retire': rust+='c.retire(7,&owner); '
    rust+=f'assert_eq!(c.live(7,&owner,42,3),{expected});'+' }\n'
rust+='''}\n#[test] fn retained_terminal_lane() { assert!(terminal_lane(9)); assert!(terminal_lane(10)); assert!(terminal_lane(11)); assert!(!terminal_lane(8)); assert!(!terminal_lane(12)); }\n#[test] fn owner_cancel_and_overflow_fail_closed() {\n let owner=std::sync::Arc::new(()); let foreign=std::sync::Arc::new(()); let mut c=OperationCustody::default();\n assert!(c.activate(7,&owner,"app")); assert!(c.owns(7,&owner)); assert!(!c.owns(7,&foreign)); assert!(!c.birth(7,&foreign,"app",42,3)); assert!(!c.birth(7,&owner,"other",42,3));\n assert!(c.birth(7,&owner,"app",42,3)); c.cancel(7,&foreign,"app",42,3); assert!(c.live(7,&owner,42,3));\n c.cancel(7,&owner,"app",42,3); assert!(!c.live(7,&owner,42,3));\n assert!(c.birth(7,&owner,"app",43,3)); for i in 0..=LIMIT as u64 { c.terminal(7,i+100,3); } assert!(!c.live(7,&owner,43,3));\n c.retire(7,&foreign); assert!(!c.activate(7,&owner,"app")); c.retire(7,&owner); assert!(c.activate(7,&foreign,"app")); assert!(!c.live(7,&foreign,43,3));\n}\n'''
witness_tests=path.with_name('custody-tests.rs').read_text()
witness_tests=witness_tests[witness_tests.index('#[test]\nfn witness_cannot_survive'): ]
rust+=witness_tests
generated=Path(__file__).parent/'🗑️generated';generated.mkdir(exist_ok=True)
with TemporaryDirectory(prefix='native-custody-',dir=generated) as work:
    src=Path(work)/'main.rs'; exe=Path(work)/('check.exe' if os.name=='nt' else 'check')
    src.write_text('mod window_custody {\n'+window+'\n}\nmod custody {\n'+source+rust+'\n}')
    rustc=shutil.which('rustc') or str(next(Path.home().glob('.rustup/toolchains/*/bin/rustc')))
    subprocess.run([rustc,'--edition=2024','--test',src,'-o',exe],check=True)
    subprocess.run([exe],check=True)
