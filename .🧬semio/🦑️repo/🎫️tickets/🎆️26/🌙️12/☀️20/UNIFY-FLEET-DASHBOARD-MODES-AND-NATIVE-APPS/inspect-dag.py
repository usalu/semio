"""Measure live graph geometry without recording labels or machine data."""
import fcntl,os,pty,sys,termios,struct,time,select,subprocess,pyte
m,s=pty.openpty()
fcntl.ioctl(s,termios.TIOCSWINSZ,struct.pack("HHHH",30,120,0,0))
env=dict(os.environ,SEMIO_LANGUAGE="en",TERM="xterm-256color",SEMIO_DASHBOARD_VIEW="dag",SEMIO_DASHBOARD_URL="http://127.0.0.1:7820")
p=subprocess.Popen([sys.argv[1],"tui"],env=env,stdin=s,stdout=s,stderr=s)
screen=pyte.Screen(120,30)
decoder=pyte.ByteStream(screen)
try:
 t=time.monotonic()
 while time.monotonic()-t<45:
    if select.select([m],[],[],.2)[0]:decoder.feed(os.read(m,65536))
    elif '╔' in ''.join(screen.display): break
    if p.poll() is not None:break
 for row in screen.display[14:28]:
    print(''.join(c if c in ' ┐└┘┌│─┬┴├┤┼◀▶╔╗╚╝═║' else '·' for c in row[19:85]))
 assert '╔' in ''.join(screen.display)
 os.write(m,b'q')
 while p.poll() is None and select.select([m],[],[],1)[0]:os.read(m,65536)
 assert p.wait(timeout=3)==0
finally:
 if p.poll()==None:p.terminate()
 os.close(m);os.close(s)
