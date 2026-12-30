"""Read-only live terminal smoke test. Never save screen contents."""
import fcntl,os,pty,sys,termios,struct,time,select,subprocess
m,s=pty.openpty()
fcntl.ioctl(s,termios.TIOCSWINSZ,struct.pack("HHHH",42,154,0,0))
env=dict(os.environ,SEMIO_LANGUAGE="en",TERM="xterm-256color",SEMIO_DASHBOARD_URL="http://127.0.0.1:7820")
p=subprocess.Popen([sys.argv[1],"tui"],env=env,stdin=s,stdout=s,stderr=s)
try:
 for key,needle in [("",b"1/"),("3",b"Outlet"),("4",b"Editing"),("5",b"1/"),("6",b"All packages"),("mz",b"dependents"),("z1",b"Machine"),("q",b"\x1b[?1049l")]:
    t=time.monotonic()
    if key:os.write(m,key.encode())
    buf=b""
    while time.monotonic()-t<45:
        if select.select([m],[],[],.15)[0]:
            buf=(buf+os.read(m,65536))[-250000:]
        elif needle in buf: break
        if p.poll() is not None:break
    print(key or 'start',needle in buf,round(time.monotonic()-t,2),flush=True)
    assert needle in buf
 assert p.wait(timeout=5)==0
finally:
 if p.poll()==None:p.terminate()
 os.close(m);os.close(s)
