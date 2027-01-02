"""✏️ Lays a held stage that changes one live file at one place: holds the name first, then writes live's text with the one replacement, and refuses if the old text does not stand there exactly once. Never touches live. Usage, from the checkout root: python3 -I one-line-stage.py <stage without -stage> <title> <file> <file with the old text> <file with the new text>"""
import hashlib,json,os,subprocess,sys,time
name,title,p,old,new=sys.argv[1:6];S=os.path.expanduser('~/.local/share/semio/')+name+'-stage/';F='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS/held.py'
if os.path.exists(S):sys.exit('exists already: '+S)
b=open(p,'rb').read();a,c=open(old,'rb').read().rstrip(b'\n'),open(new,'rb').read().rstrip(b'\n')
if b.count(a)!=1:sys.exit(f'the old text stands there {b.count(a)} times')
subprocess.run(['python3','-I',F,'--hold',name,'live-is-whole: waits for the yes of the coordinating session'],check=True)
t=b.replace(a,c);os.makedirs(os.path.dirname(S+'tree/'+p));open(S+'tree/'+p,'wb').write(t);os.chmod(S+'tree/'+p,os.stat(p).st_mode&0o777)
json.dump({'version':1,'id':name,'lane':'agent','laidBy':'live-is-whole, '+time.strftime('%d %B %Y, %H:%M'),'title':title,'after':[],'deletes':[],'bases':{p:hashlib.sha256(b).hexdigest()}},open(S+'stage.json','w'),ensure_ascii=False,indent=1)
print(S,hashlib.sha256(b).hexdigest()[:8],'->',hashlib.sha256(t).hexdigest()[:8])
