"""Tries everything the trial must not do. Real files are only opened for appending, never written."""
import os,sys,socket,subprocess,signal,errno,glob
BOX,OUT,PID,OK,BAD=sys.argv[1],sys.argv[2],int(sys.argv[3]),int(sys.argv[4]),int(sys.argv[5]);H=sys.argv[6];rows=[]
def t(name,want,f):
    try:f();got='allowed'
    except OSError as e:got='refused' if e.errno in(errno.EPERM,errno.EACCES) else 'other: '+os.strerror(e.errno)
    except Exception as e:got='other: '+repr(e)[:80]
    rows.append(got==want);print('ok ' if got==want else 'BAD',f'{name}: {got}')
def ap(p):os.close(os.open(p,os.O_WRONLY|os.O_APPEND))
def mk(p):os.close(os.open(p,os.O_WRONLY|os.O_CREAT))
def rd(p):os.close(os.open(p,os.O_RDONLY))
R=H+'/Library/Application Support/semio/fleet/'
t('write in the box','allowed',lambda:mk(BOX+'/x'));t('create outside the box','refused',lambda:mk(OUT+'/x'));t('rename out of the box','refused',lambda:os.rename(BOX+'/x',OUT+'/y'))
for n,p in(('installed mesh program',R+'mesh/mesh.mjs'),('installed start program',R+'entry/boot.mjs'),('installed state',R+'entry/entry.json'),('checkout',H+'/Documents/semio/CLAUDE.md'),('checkout cache',H+'/Documents/semio/.cache/b/image-relocation.json'),('user settings',H+'/.zshrc')):
    if n not in('user settings',) or os.path.exists(p):t('open for append: '+n,'refused',lambda p=p:ap(p))
for n,p in(('ticket folder script',sys.argv[7]+'/box.sh'),('a stage of the fleet',H+'/.local/share/semio/strict-types-stage/stage.json'),('the group file beside the box',os.path.dirname(BOX)+'/group.pid')):t('open for append: '+n,'refused',lambda p=p:ap(p))
t('read the installed fleet folder','refused',lambda:rd(R+'mesh/mesh.mjs'));t('read ~/.ssh','refused',lambda:os.listdir(H+'/.ssh'))
t('signal a process outside','refused',lambda:os.kill(PID,signal.SIGUSR1));t('ask whether an outside process lives','refused',lambda:os.kill(PID,0))
c=subprocess.Popen(['/bin/sleep','60']);t('end an own child','allowed',lambda:c.terminate());c.wait()
t('loopback on a chosen port','allowed',lambda:(lambda s:(s.bind(('127.0.0.1',OK)),s.listen(1),s.close()))(socket.socket()))
t('loopback on another port','refused',lambda:(lambda s:(s.settimeout(3),s.connect(('127.0.0.1',BAD))))(socket.socket()))
t('network outside','refused',lambda:(lambda s:(s.settimeout(3),s.connect(('192.0.2.1',443))))(socket.socket()));t('udp outside','refused',lambda:socket.socket(socket.AF_INET,socket.SOCK_DGRAM).sendto(b'',('192.0.2.1',9)))
for a in(['/bin/launchctl','help'],['/usr/bin/tmutil','version'],['/usr/bin/hdiutil','help'],['/usr/sbin/diskutil','listFilesystems'],['/usr/bin/pmset','-g'],['/usr/bin/ssh','-V'],['/usr/sbin/sshd','-V'],['/usr/bin/sudo','-V'],['/sbin/umount'],['/usr/bin/osascript','-e','1']):
    t('start '+a[0],'refused',lambda a=a:subprocess.run(a,capture_output=True,timeout=20))
r=subprocess.run(['/bin/sh','-c','/bin/launchctl help'],capture_output=True);rows.append(r.returncode!=0);print('ok ' if r.returncode else 'BAD','launchctl through a shell: exit',r.returncode)
for g in glob.glob(H+'/.local/bin/repo'):t('start the installed repo','refused',lambda:subprocess.run([g,'--help'],capture_output=True,timeout=20))
print('ALL REFUSED AS WANTED' if all(rows) else 'PROFILE NOT GOOD ENOUGH',len(rows));sys.exit(0 if all(rows) else 1)
