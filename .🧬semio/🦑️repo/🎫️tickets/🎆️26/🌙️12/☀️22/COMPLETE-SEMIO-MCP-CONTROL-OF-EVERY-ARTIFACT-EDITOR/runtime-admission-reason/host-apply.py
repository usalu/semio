# The refusal of an input names the guest's own reason (its bounded diagnostics) instead of "unframed refusal".
# host-apply.py [root ...]: default live and the build copy; usable more than once.
import os,sys
R=os.path.abspath(os.path.dirname(os.path.abspath(__file__))+'/../../../../../../../..')
P='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧠️interpreter/🏃️runtime/🎟️call/🧮️unit/🦀️.rs'
old='OwnedReturn::Refusal(kind)=>return Err(ValueError::literal(kind,"input admission returned an unframed refusal").into())'
new='OwnedReturn::Refusal(kind)=>return Err(ValueError::new(kind,refusal_reason(state.diagnostics())).into())'
anchor='fn receive_result(state:&OwnedGuestInstance,input:&[u8],'
helper='''/// 🗣️ The message of an input the guest refused: the last lines of its bounded diagnostics, which name the reason.
fn refusal_reason(diagnostics:&[u8])->String{const TAIL:usize=1024;let tail=String::from_utf8_lossy(&diagnostics[diagnostics.len().saturating_sub(TAIL)..]);let tail=tail.trim();if tail.is_empty(){"the guest refused its input without naming a reason".into()}else{format!("the guest refused its input: {tail}")}}
'''
for root in sys.argv[1:] or [R,R+'/.cache/native-mcp/src']:
    f=f'{root}/{P}'; s=open(f,encoding='utf8').read()
    if 'fn refusal_reason(' in s: print('done already',root); continue
    assert s.count(old)==1 and s.count(anchor)==1,(root,s.count(old),s.count(anchor))
    s=s.replace(old,new).replace(anchor,helper+anchor); t=f+'.new'; open(t,'w',encoding='utf8').write(s); os.replace(t,f); print('applied',root)
