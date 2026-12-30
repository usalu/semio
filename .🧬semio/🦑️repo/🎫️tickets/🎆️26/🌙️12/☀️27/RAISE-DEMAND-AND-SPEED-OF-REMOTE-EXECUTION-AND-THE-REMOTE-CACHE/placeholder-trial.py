import fcntl,os,struct,sys,time
M,way=sys.argv[1:3];MB=2**20
free=lambda:(lambda s:s.f_bavail*s.f_frsize/MB)(os.statvfs(M))
def pre(path,size,sized):
    fd=os.open(path,os.O_CREAT|os.O_RDWR);fcntl.fcntl(fd,42,struct.pack('Iiqqq',4,3,0,size,0))
    if sized: os.ftruncate(fd,size)
    os.fsync(fd);os.close(fd)
def fill():
    n=0
    with open(M+'/other','wb',buffering=0) as f:
        try:
            while True:n+=f.write(os.urandom(MB))
        except OSError:pass
        os.fsync(f.fileno())
    return n//MB
if way=='pieces':
    for i in range(10):pre(f'{M}/b{i}',10*MB,False)
else: pre(M+'/b',100*MB,way!='unsized')
before=free();other=fill();full=free();t=time.time()
if way=='pieces':
    for i in range(4):os.unlink(f'{M}/b{i}')
else:
    fd=os.open(M+'/b',os.O_RDWR);os.ftruncate(fd,60*MB)
    if way=='fullsync':fcntl.fcntl(fd,51)
    os.close(fd)
cut=(time.time()-t)*1e3;now=free();wait=None
for _ in range(400):
    if free()-full>=35:wait=(time.time()-t)*1e3;break
    time.sleep(.025)
n=0;t2=time.time()
try:
    with open(M+'/entry','wb',buffering=0) as g:
        while n<35*MB:n+=g.write(os.urandom(MB))
        os.fsync(g.fileno())
except OSError:pass
print(f"{way:9} held {before:.0f} free before fill; other wrote {other}; free when full {full:.1f}; shrink call {cut:.1f} ms, free at once {now:.1f}; room back after {'never in 10 s' if wait is None else str(round(wait))+' ms'}; store wrote {n//MB} of 35 MB")
