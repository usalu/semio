"""🧪️ The affected tests of the two waiting-small stages without the two of waiting outside itself, one after the other under the strict lock in the copy turn-9; a test file whose text in the copy differs from the stage gets the stage's text first. usage, from the checkout root: python3 -I outside/rest-of-the-tests.py"""
import os,shutil,subprocess
O=os.path.dirname(os.path.abspath(__file__))+"/";H=os.path.expanduser("~/.local/share/semio/");S=H+"a-waiting-command-waits-outside-stage/tree/";M=H+"bounded-mirrors/turn-9/"
files=[l for l in open(O+"../wait-outside-tests.txt",encoding="utf8").read().split("\n") if l and "🚶️outside/🧪️tests" not in l]
for f in files:
    if os.path.exists(S+f) and open(S+f,"rb").read()!=open(M+f,"rb").read():print("copy had another text:",f[-60:],flush=True);shutil.copyfile(S+f,M+f)
raise SystemExit(subprocess.run([O+"under-the-lock.sh",*files],env={**os.environ,"LOCK_LOG":"rest"}).returncode)
