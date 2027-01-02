"""🧩️ Rings when no Rust module named below a folder is absent any more, for the program bridge or for the plugin with what it stands on; asks mods-without-file.py every five minutes, so files named later count too. Test modules do not count. Usage, from the checkout root: python3 -I ready-to-compile.py <hours>"""
import os,subprocess,sys,time
D=os.path.dirname(os.path.abspath(__file__));M='🧰️framework/🛍️products/💻️os/🔨️modules/';V='🧰️framework/🔨️modules/'
G={'bridge':[M+'📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge',M+'📡️spr',V+'🖱️ui/🎬️scene'],'plugin':[M+'🔌️plugin',M+'📡️spr',V+'🖱️ui/🎬️scene',V+'🧵️job']}
for F in G.values():
    for f in F:
        if not os.path.isdir(f):sys.exit('no such folder: '+f)
def absent(f):
    r=subprocess.run(['nice','-n','19',sys.executable,'-I',D+'/mods-without-file.py',f],capture_output=True,text=True)
    if r.returncode or 'named and absent' not in r.stdout:return ['NO ANSWER for '+f]
    return [l.strip() for l in r.stdout.split('named and absent',1)[1].split('\n') if '<-' in l and '🧪️tests/' not in l.split('<-')[0] and '-tests.rs' not in l]
end=time.time()+3600*float(sys.argv[1]);first=True
while time.time()<end:
    A={f:absent(f) for f in {f for F in G.values() for f in F}}
    for g,F in G.items():
        n=sum((A[f] for f in F),[])
        if first:print(time.strftime('%T'),g,len(n),'absent',*[x[:150] for x in n],sep='\n  ',flush=True)
        if not n:print(time.strftime('%T'),g,'names nothing absent: ring remote-exec');sys.exit()
    first=False;time.sleep(300)
print('not ready in that time')
