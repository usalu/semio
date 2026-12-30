"""🔁️ Can the copies be read back? Checks each database for damage and unpacks random texts against their checksum. Reads only. Usage: python3 -I read-back.py <count> <m06> …"""
import hashlib,os,random,sqlite3,sys,zlib
for m in sys.argv[2:]:
    d=sqlite3.connect("file:"+os.path.expanduser(f"~/.local/share/semio/{m}-unsent.sqlite")+"?mode=ro",uri=True,timeout=60);keys=[k for k, in d.execute("select sha256 from texts")];good=0
    for k in random.sample(keys,min(int(sys.argv[1]),len(keys))):good+=hashlib.sha256(zlib.decompress(d.execute("select z from texts where sha256=?",(k,)).fetchone()[0])).hexdigest()==k
    print(m,"database",d.execute("pragma quick_check").fetchone()[0],"| texts",len(keys),"| read back",good,"of",min(int(sys.argv[1]),len(keys)))
