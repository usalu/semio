"""🗜️ Compare lossless prefix compression of two historical private CLI derivative archives."""
from pathlib import Path as P
from compression import zstd
import gzip,sys,hashlib,time,resource
t=P(__file__).parent;g=t/"🗑️generated"
reference=g/"cs/graph-materials/repo.gz"
group=sorted((p for p in (g/"cs").glob("*/repo.gz") if p.is_file()),key=lambda p:p.stat().st_size)
if len(sys.argv)>2:reference,target=(g/"cs"/arg/"repo.gz" for arg in sys.argv[1:3])
else:reference,target=group[len(group)//2:len(group)//2+2]
start=time.monotonic()
with gzip.open(reference,"rb") as f:known=f.read(160*1024*1024+1)
assert len(known)<=160*1024*1024
dictionary=zstd.ZstdDict(known,is_raw=True);del known
options={zstd.CompressionParameter.compression_level:2,zstd.CompressionParameter.window_log:27,zstd.CompressionParameter.enable_long_distance_matching:1}
compressed=zstd.ZstdCompressor(options=options,zstd_dict=dictionary.as_prefix)
h=hashlib.sha256();parts=[]
with gzip.open(target,"rb") as source:
    while chunk:=source.read(1<<20):h.update(chunk);parts.append(compressed.compress(chunk))
parts.append(compressed.flush());data=b"".join(parts);del parts,compressed
decode=zstd.ZstdDecompressor(zstd_dict=dictionary.as_prefix,options={zstd.DecompressionParameter.window_log_max:28})
out=hashlib.sha256()
for i in range(0,len(data),1<<16):
    chunk=decode.decompress(data[i:i+(1<<16)],1<<20);out.update(chunk)
    while not decode.needs_input and not decode.eof:out.update(decode.decompress(b"",1<<20))
assert decode.eof and h.digest()==out.digest()
print({"reference":reference.parent.name,"target":target.parent.name,"original":target.stat().st_size,"delta":len(data),"rss":resource.getrusage(resource.RUSAGE_SELF).ru_maxrss,"seconds":time.monotonic()-start})
