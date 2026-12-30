"""📖️ Every word of seven letters or more in live's sources (.rs .ts .tsx .mjs, tickets left out), one per line, into `live-words.txt` of the unsealed folder: to tell which names of a package exist nowhere. Usage: live-words.py"""
import os,re,subprocess,time
R='/Users/ueli/Documents/semio/';W=re.compile(rb'[A-Za-z_]\w{6,}',re.A);env={**os.environ,'GIT_CONFIG_COUNT':'1','GIT_CONFIG_KEY_0':'core.fsmonitor','GIT_CONFIG_VALUE_0':'false','GIT_OPTIONAL_LOCKS':'0'};t=time.time();s=set();n=0
for p in subprocess.run(['git','ls-files','-z','--cached','--','*.rs','*.ts','*.tsx','*.mjs'],capture_output=True,cwd=R,env=env).stdout.decode().split('\0'):
    if p and '🎫️tickets' not in p:
        try:s.update(W.findall(open(R+p,'rb').read()));n+=1
        except OSError: pass
o=os.path.expanduser('~/.local/share/semio/unsealed-2026-12-29/live-words.txt');open(o+'.part','wb').write(b'\n'.join(sorted(s)));os.replace(o+'.part',o);print(time.strftime('%T'),n,'files',len(s),'words',round(time.time()-t),'s')
