#!/usr/bin/env python3
"""🧵️ Runs own-lines-trial.py for several files one after the other, at the lowest priority."""
import glob,json,os,shutil,subprocess,time
H=os.path.expanduser("~/.local/share/semio/");L="/Users/ueli/Documents/semio/";T=os.path.dirname(os.path.abspath(__file__));OLD="/Users/Shared/semio-store/v1/native/darwin-aarch64/001797831175781-fb1d489bee6b1ff4/repo";K="/private/tmp/claude-501/s/721204036117/scratchpad/"
N="norm-deferred-work-only-stage";X="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/";J="🧰️framework/🔨️modules/🧵️job/"
text=lambda mac,own:[x for x in glob.glob(H+f"own-texts-secured/{mac}/{own}*") if not x.endswith(".path")][0]
ROWS=[(X+"📐️measure-records/🦀️.rs",text("g1-m06","74193507"),"g1-m03","48756ada25fe"),(X+"📐️document-records/🦀️.rs",text("g1-m06","f48686da"),"g1-m03","31ee4f3f93d3"),(J+"🛬️receiving/🧪️testing/👁️progress/🦀️.rs",None,"g1-m12","d6397eb1ce93"),(J+"🛬️receiving/🪙️budget/🦀️.rs",None,"g1-m12","6995f65d325a"),(J+"🦀️.rs",None,"g1-m02","ebcf60207fe7"),(J+"🦀️.rs",None,"g1-m11","f2ecb4af9d9a")]
ROWS=ROWS[:2]
for i,(p,new,mac,own) in enumerate(ROWS,11):
    shutil.copyfile(L+p,K+f"own-live-{i}");print("\n=====",time.strftime("%T"),mac,own,p[-60:],flush=True)
    subprocess.run(["nice","-n","19","repo","capacity","run","--memory=1024","--","env","TRIAL=own-lines-trial.py","zsh",T+"/base-trial.sh",OLD,H+f"trial-own-row-{i}","--expect=today","--path="+p,"--live="+K+f"own-live-{i}","--new="+(new or H+N+"/tree/"+p),f"--own={mac}:{text(mac,own)}"],cwd=L)
print("\n===== deletions",flush=True);subprocess.run(["nice","-n","19","repo","capacity","run","--memory=1024","--","env","TRIAL=leftover-delete-trial.py","zsh",T+"/base-trial.sh",OLD,H+"trial-own-row-20","--expect=today"],cwd=L)
print("end",time.strftime("%T"))
