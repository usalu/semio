import os,sys
root=sys.argv[1]; src="/Users/ueli/.frz/ccx/node_modules"; live="/Users/ueli/Documents/semio/"
nm=root+"/node_modules"; os.makedirs(nm+"/@semio-tech")
for n in os.listdir(src):
    if n!="@semio-tech": os.symlink(os.path.realpath(src+"/"+n), nm+"/"+n)
miss=[]
for n in os.listdir(src+"/@semio-tech"):
    t=os.path.realpath(src+"/@semio-tech/"+n)
    if t.startswith(live):
        c=root+"/"+t[len(live):]
        if os.path.exists(c): t=c
        else: miss.append(n)
    os.symlink(t,nm+"/@semio-tech/"+n)
print("left pointing at live:",len(miss),miss[:6])
