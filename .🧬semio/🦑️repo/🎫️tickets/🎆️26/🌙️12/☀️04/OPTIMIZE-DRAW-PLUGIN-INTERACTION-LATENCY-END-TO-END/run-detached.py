import subprocess,sys,time
out=open(sys.argv[1],"w");t=time.time()
p=subprocess.Popen(["repo","test-file",sys.argv[2]],stdin=subprocess.DEVNULL,stdout=out,stderr=subprocess.STDOUT,start_new_session=True)
rc=p.wait();out.write(f"\nexit {rc} after {time.time()-t:.1f}s\n");out.close()
