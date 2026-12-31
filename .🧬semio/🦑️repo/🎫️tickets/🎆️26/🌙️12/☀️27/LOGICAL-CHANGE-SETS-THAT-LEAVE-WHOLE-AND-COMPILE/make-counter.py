"""🧪️ Copies next-binary-rounds-stage to next-binary-counter-stage and removes six rules, one line each; every named test must then be red by its own assertion."""
import os,shutil,json
H=os.path.expanduser('~/.local/share/semio'); source=f'{H}/next-binary-rounds-stage'; target=f'{H}/next-binary-counter-stage'
shutil.rmtree(target,ignore_errors=True); shutil.copytree(source,target,symlinks=True)
p=f'{target}/stage.json'; t=open(p,encoding='utf8').read(); open(p,'w',encoding='utf8').write(t.replace('next-binary-rounds-stage','next-binary-counter-stage'))
R=f'{target}/tree/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica'
def cut(file,old,new):
    p=f'{R}/{file}'; t=open(p,encoding='utf8').read(); assert t.count(old)==1,(file,old,t.count(old)); open(p,'w',encoding='utf8').write(t.replace(old,new))
publish='🔄️engine-refresh/📮️publish/🦀️.rs'
cut('📜️engine-history/🦀️.rs','let at = self.read.get(segment).copied().unwrap_or(0);','let at = 0u64;')
cut(publish,'else if moved || older && written_on.as_ref() == Some(&head_sha) { written_on = None; }','else if false { written_on = None; }')
cut(publish,'if (blind == "stale" || chained) && !judged && !revert','if (blind == "stale") && !judged && !revert')
cut(publish,'if let Some(missing) = waits {','if let Some(missing) = waits.filter(|_| false) {')
cut(publish,'if at_risk > confirmed.unwrap_or(0) {','if false && at_risk > confirmed.unwrap_or(0) {')
cut(publish,'row["merged"]["hlc"] != head_hlc.as_str() && ','')
print('counter stage made')
