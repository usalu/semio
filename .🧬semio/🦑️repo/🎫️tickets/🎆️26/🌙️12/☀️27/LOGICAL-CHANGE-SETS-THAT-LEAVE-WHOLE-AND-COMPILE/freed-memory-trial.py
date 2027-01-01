import ctypes,subprocess,os,re,sys,time
L=ctypes.CDLL(None);L.malloc.restype=ctypes.c_void_p;L.malloc.argtypes=[ctypes.c_size_t];L.free.argtypes=[ctypes.c_void_p];L.malloc_zone_pressure_relief.restype=ctypes.c_size_t;L.malloc_zone_pressure_relief.argtypes=[ctypes.c_void_p,ctypes.c_size_t];L.malloc_default_zone.restype=ctypes.c_void_p
f=lambda:re.search(r"Footprint: (\d+ \w+)",subprocess.run(["footprint","-p",str(os.getpid())],capture_output=True,text=True).stdout)[1]
size=int(sys.argv[1])<<20;n=400//int(sys.argv[1]) if size else 0
P=[L.malloc(size) for _ in range(n)]
for p in P:ctypes.memset(p,1,size)
a=f();[L.free(p) for p in P];b=f();r=L.malloc_zone_pressure_relief(L.malloc_default_zone(),0)>>20;c=f();time.sleep(4);print(f"{n} x {size>>20} MB: used {a}, freed {b}, relief default zone {r} -> {c}, 4 s later {f()}")
