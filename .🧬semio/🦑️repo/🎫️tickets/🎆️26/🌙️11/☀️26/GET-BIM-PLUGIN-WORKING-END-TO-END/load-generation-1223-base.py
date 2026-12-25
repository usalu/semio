import os,re,shutil,subprocess,sys
R='/Users/ueli/Documents/semio'
T=R+'/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END'
G='/private/tmp/claude-501/s/635607562008/scratchpad/generation'
STACK=['history-id-guard-1223','split-durable-group-1223','history-copy-1223','history-rescue-1223','history-rescue-rest-1223','load-failed-no-overwrite-1223-react','load-failed-no-overwrite-1223-wgpu','load-failed-wgpu-notice-1223']
dst=G+'/'+sys.argv[1]
extra=open(G+'/extra.txt').read().split('\n') if os.path.exists(G+'/extra.txt') else []
shutil.rmtree(dst,ignore_errors=True); os.makedirs(dst)
files=set(f for f in extra if f)
for p in STACK:
    for line in open(f'{T}/{p}.patch','rb').read().split(b'\n'):
        if line.startswith((b'--- ',b'+++ ')):
            n=line[4:].split(b'\t')[0].rstrip(b'\r').decode()
            if n!='/dev/null': files.add(n[2:] if n[:2] in('a/','b/') else n)
for f in files:
    if os.path.isfile(R+'/'+f):
        os.makedirs(os.path.dirname(dst+'/'+f),exist_ok=True); shutil.copyfile(R+'/'+f,dst+'/'+f)
for p in STACK:
    r=subprocess.run(['patch','-p1','--binary','-E','-F0','-N','--no-backup-if-mismatch','-d',dst,'-i',f'{T}/{p}.patch'],capture_output=True,text=True)
    print(p,r.returncode, '' if r.returncode==0 else r.stdout[-1500:])
