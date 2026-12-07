import os,sys
Q=sys.argv[2]
L=open(Q,encoding="utf8").read().split("\n")
L=[l for l in L if l.split(" ")[0] not in("RC1g","RC1j","RC1k")]
at=lambda name:[n for n,l in enumerate(L) if l.startswith(name+" ")][0]
L.insert(at("RC1i")+1,"RC1k /Users/ueli/semio-wave-sp/1206/RC1/k")
L.insert(at("RC1i")+1,"RC1j /Users/ueli/semio-wave-sp/1206/RC1/j")
L.insert(at("RC1f")+1,"RC1g /Users/ueli/semio-wave-sp/1206/RC1/g RC1b,RC1e,RC1f")
tmp=sys.argv[3]+".rc1tmp";open(tmp,"w",encoding="utf8").write("\n".join(L));os.replace(tmp,sys.argv[3])
