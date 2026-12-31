import os,subprocess,sys,time
os.chdir('/Users/ueli/Documents/semio')
L='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library';M='🧰️framework/🔨️modules/'
for name,roots in (("coarse",['🧰️framework/🛍️products/🦑️repo','🧰️framework/🔨️modules']),("narrow",[L,M+'🏃️process',M+'🧬️schema',M+'📁️filesystem'])):
    t=time.time()
    out=subprocess.run(['git','ls-files','-z','-co','--exclude-standard','--',*roots],capture_output=True,env={**os.environ,'GIT_OPTIONAL_LOCKS':'0'}).stdout.split(b'\0')
    listed=time.time()-t;t=time.time();n=b=0
    for p in out:
        try:s=os.lstat(p)
        except OSError:continue
        n+=1;b+=s.st_size
    print(name,n,'files',b//1000000,'MB, listed',round(listed,1),'s, stat all',round(time.time()-t,1),'s',flush=True)
