import json,glob,os,re
S="/Users/Shared/semio-store/v1"
sym=re.compile(rb"withNativePlatformImportedStateChildStorageV1|NativePersistentStateCustodyProofV1|readCommittedPersistentDataDirectoryV1|releaseNativeStoragePersistentStateAllocationV1|requoteReleasedRepositoryProductsChargeV1|withExistingRepositoryStrictCommandLeasesV1|inspectRepositoryProductsTransferChargeV1|withExistingRepositoryProductsReadV1")
seen=set()
for f in glob.glob(S+"/origins/*/segments/*.jsonl"):
    for l in open(f,encoding="utf8",errors="replace"):
        try:e=json.loads(l)
        except: continue
        for k in ("sha256","base"):
            b=e.get(k)
            if not b or b in seen: continue
            seen.add(b)
            p=f"{S}/blobs/{b[:2]}/{b}"
            if not os.path.exists(p): continue
            d=open(p,"rb").read()
            m=set(x.decode() for x in sym.findall(d))
            if m: print(e["hlc"],e.get("operation"),k,b[:12],e.get("path","")[-90:],sorted(m))
print("scanned",len(seen))
