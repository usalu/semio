# Everything of the checkout rule into the build copy for the one integration turn: pin-release.py, pin-all.py, the test files
# and the module line only the copy lacks, plus the reactor job pump. pin-copy.py [<copy root>] [--list]; usable more than once. No build.
import os,subprocess,sys
T=os.path.dirname(os.path.abspath(__file__)); os.chdir(os.path.abspath(T+'/../../../../../../..'))
args=[a for a in sys.argv[1:] if not a.startswith('--')]; C=args[0] if args else '.cache/native-mcp/src'; listing='--list' in sys.argv
S='🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store'
LANE=S+'/⚙️engine/🎞️live/📥️lifted/🏪️store/🛰️history-lane-commands-and-outbound/🦀️.rs'
VIEWER=S+'/🧪️tests/🧪️viewer-head/🦀️.rs'
QUEUED=S+'/🧪️tests/🧪️published-reload/🦀️.rs'; CORPUS=S+'/🧪️tests/🧫️fixtures/🧫️published-reload/🔣️.json'
COMPANION=S+'/🧩️composition/🗄️durable-group/🧪️tests/🥧️companion/🦀️.rs'
if listing:
    sys.exit('run pin-release.py --list and pin-all.py --list; this also writes '+', '.join([VIEWER,QUEUED,CORPUS,COMPANION]))
def run(script):
    if subprocess.run([sys.executable,f'{T}/{script}',C]).returncode: sys.exit('error: '+script)
for path in (QUEUED,CORPUS):
    if not os.path.exists(f'{C}/{path}'):
        os.makedirs(os.path.dirname(f'{C}/{path}'),exist_ok=True); open(f'{C}/{path}','wb').write(open(path,'rb').read())
if 'fn release_checkout' not in open(f'{C}/{LANE}',encoding='utf8').read(): run('pin-release.py')
run('pin-all.py')
viewer=open(f'{C}/{VIEWER}',encoding='utf8').read()
if 'an_edit_after_a_checkout_is_shown' not in viewer:
    at=viewer.index('async fn a_content_revision_names_a_head'); at=viewer.rindex('\n\n',0,at)+2
    open(f'{C}/{VIEWER}','w',encoding='utf8').write(viewer[:at]+open(T+'/pin-release-law.rs',encoding='utf8').read()+'\n'+viewer[at:])
module=open(f'{C}/{COMPANION}',encoding='utf8').read()
if 'mod published_reload_tests;' not in module:
    line='mod outbound_announcement_tests;\n'
    if module.count(line)!=1: sys.exit('error: anchor in the durable-group companion')
    open(f'{C}/{COMPANION}','w',encoding='utf8').write(module.replace(line,line+'#[path = "../../../../🧪️tests/🧪️published-reload/🦀️.rs"]\nmod published_reload_tests;\n'))
# the reactor turn's job pump slices with abi::step (the two reactor laws jobs-reactor.sh was queued for)
PUMP='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/🧵️spawned-jobs/🦀️.rs'
open(f'{C}/{PUMP}','wb').write(open(PUMP,'rb').read())
print('PIN-COPIED')
