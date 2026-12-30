"""📝️ Writes `group-2-diffs/6-changed-since-0655.md`: every file of group 2 whose stage text differs from the text accepted on 28 December, 06:55, as plain `diff -U2` output. usage: python3 -I group-2-changes.py"""
import json,os,subprocess
H=os.path.expanduser('~/.local/share/semio/');A=H+'check-group-2c-a-stage.before-rebase/';B=H+'check-group-2c-a-stage/';D=os.path.dirname(os.path.abspath(__file__))+'/group-2-diffs/'
paths=sorted(json.load(open(B+'stage.json'))['bases']);out=[];n=0
for p in paths:
    a,b=A+'tree/'+p,B+'tree/'+p
    if not os.path.exists(b):out.append(f'\n## {p}\n\nMISSING IN THE STAGE\n');continue
    t=subprocess.run(['diff','-U2','--label','accepted','--label','now',a if os.path.exists(a) else '/dev/null',b],capture_output=True,text=True).stdout
    if t:n+=1;out.append(f'\n## {p}{"" if os.path.exists(a) else " (new)"}\n\n```diff\n{t}```\n')
head=f'''# Group 2: changed since the text accepted on 28 December, 06:55

{n} files. Plain `diff` output, not the renderer of parts 1 to 5 (that one shows two lines of `landChainUnionV1` in the wrong order in part 1; the stage's text is right).

1. **Rebase on live of 19:49.** Two files had moved; both sides are kept: `checkout-test/client` (live's `waitingMilliseconds`) and `stage-run` (live moved `stageOverlayLockV1` to `retention`).
2. **Who judged a merged text** (`🧑‍⚖️judged`): in the last lines, the JSON result and `landings.md`. The unjudged ones stand first and name `--hold`. Only a gate that passed and whose recorded inputs name the file counts: the type check for scripts, the Rust gate for `.rs`, and green tests that import or name the file. Not counted, although they may have read it: folders beside a test, computed paths, the suite law. So "nothing judged" can appear too often, not too rarely.
3. **`green` in a gate's row:** the test files that really ran green. A red that live has too, a file without an answer and one no worker took are not in it.
4. **End-to-end run** (`🧪️tests/🎬️end-to-end`): the real command as its own process, cases a to f; Ctrl-C both in the checks and between two written files.
5. A type error in the test `🤝️beside` (live's policy had gained a field).
'''
open(D+'6-changed-since-0655.md','w',encoding='utf8').write(head+''.join(out));print(n,'files')
