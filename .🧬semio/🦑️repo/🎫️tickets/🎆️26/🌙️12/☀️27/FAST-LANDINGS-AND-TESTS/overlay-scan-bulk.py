import os,ctypes,struct,time,threading,queue,sys
lib=ctypes.CDLL(None,use_errno=True)
class AL(ctypes.Structure): _fields_=[('n',ctypes.c_ushort),('r',ctypes.c_ushort),('c',ctypes.c_uint32),('v',ctypes.c_uint32),('d',ctypes.c_uint32),('f',ctypes.c_uint32),('k',ctypes.c_uint32)]
R=0x80000000;NAME=1;OBJ=8;MOD=0x400;ACC=0x1000
a=AL(5,0,R|NAME|OBJ|MOD|ACC,0,0,0,0x200)
root=os.path.realpath(os.path.expanduser('~/.l/3f08/warm-0'))+'/🧰️framework';t=time.time()
q=queue.LifoQueue();q.put(root);C=[0,0,0,0];L=threading.Lock()
def work():
    b=ctypes.create_string_buffer(1<<18)
    while True:
        p=q.get()
        if p is None: return
        try: fd=os.open(p,os.O_RDONLY|os.O_DIRECTORY)
        except OSError: q.task_done();continue
        f=n=sh=0
        while True:
            k=lib.getattrlistbulk(fd,ctypes.byref(a),b,1<<18,0x20|8)
            if k<=0: break
            o=0;raw=b.raw
            for _ in range(k):
                ln,c,v,d_,fi,fk=struct.unpack_from('<I5I',raw,o);x=o+24
                no,nl=struct.unpack_from('<iI',raw,x);name=raw[x+no:x+no+nl-1].decode();x+=8
                ty,=struct.unpack_from('<I',raw,x);x+=4
                ms,mn,as_,an=struct.unpack_from('<4q',raw,x);x+=32
                if ty==2: q.put(p+'/'+name)
                elif ty==1:
                    n+=1;f+=(as_,an)>(ms,mn)
                    if fk&0x200: sh+=struct.unpack_from('<Q',raw,x)[0]&1
                o+=ln
        os.close(fd)
        with L: C[0]+=1;C[1]+=n;C[2]+=f;C[3]+=sh
        q.task_done()
W=[threading.Thread(target=work,daemon=True) for _ in range(int(sys.argv[1]))];[w.start() for w in W];q.join()
print('threads',len(W),'dirs,files,read,shared',C,'seconds',round(time.time()-t,2))
