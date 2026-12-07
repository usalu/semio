import sys,os,subprocess
# usage: RS83-live.py <stage dir> : for each tree file, show live lines removed by the stage vs tip? (diff live -> stage tree, only '-' lines)
S=sys.argv[1];R=os.environ.get("TIP","/Users/ueli/Documents/semio")+"/"
for dp,_,fs in os.walk(S+"/tree"):
    for f in fs:
        a=dp+"/"+f;p=os.path.relpath(a,S+"/tree");l=R+p
        if not os.path.exists(l):print("NEW",p[-80:]);continue
        r=subprocess.run(["diff",l,a],capture_output=True,text=True).stdout.split("\n")
        rem=[x for x in r if x.startswith("< ")]
        print("==",p[-80:],"removed live lines:",len(rem),"added:",len([x for x in r if x.startswith("> ")]))
        for x in rem[:int(sys.argv[2]) if len(sys.argv)>2 else 8]:print("  ",x[:170])
