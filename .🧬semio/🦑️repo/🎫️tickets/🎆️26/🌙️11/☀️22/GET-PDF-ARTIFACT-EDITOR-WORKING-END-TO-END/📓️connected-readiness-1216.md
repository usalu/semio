# Connected readiness and custody

The official grouped PDF proof comes from `acceptance-official-smoke.ts <CUT_MODULE> <SOURCE_ROOT>`. Connected activation takes that proof, the paired managed PDF module and source root, plus completed prototype Space/Stdio custody. It checks the PDF's exact managed cut and installed fingerprint. Its Space/Stdio custody contract checks a completed prototype receipt, raw hashes, and, for reseeding, the installed module, descriptor, shim and vendor identities; it does not assert that the custody receipt has the same source cut as the PDF. Therefore historical component custody must remain identified as historical, not described as new-cut provenance. The existing Space/Stdio receipt is `🗑️generated/prerequisites-custody-LU4pBk/receipt.json`; the two inputs remain gzip-compressed and a prior audit independently streamed and hashed them. The current PDF boot produces Stdio and PDF components, not the Space component, and cannot alone issue a complete two-component custody receipt. `observe-lean4-wasm.ts <managed-log-basename> prerequisites` requires both actual completed Cargo outputs and their original managed log; it must not be used to invent a cut binding.

Raw restoration was deferred: the two receipts total 408,876,442 bytes, and observed host free space was 31,203,323,904 bytes. Restoring them would leave approximately 28.68 GiB, below the previously established 28.83 GiB minimum evidence-based lane admission threshold. Once the PDF owner no longer needs that headroom, the following managed command streams each gzip in bounded chunks into an exclusive temporary file, checks receipt size and SHA-256, and moves it into the custody directory only after verification. It refuses to overwrite an existing raw file. Set `CUSTODY` to the absolute directory above.

```sh
repo tools exec --light python3 -- -c 'import gzip,hashlib,json,os,sys; from pathlib import Path
p=Path(sys.argv[1]); r=json.loads((p/"receipt.json").read_text()); assert r["version"]==1 and r["state"]=="complete" and r["cargoFinished"]=="prototype"
names={"semio_hub_space_component.wasm","semio_hub_stdio_component.wasm"}; rows={x["name"]:x for x in r["files"]}; assert names<=rows.keys()
for name in sorted(names):
 row=rows[name]; dst=p/name; tmp=p/(name+".restore-pending"); assert not dst.exists() and not tmp.exists(); size=0; h=hashlib.sha256()
 try:
  with gzip.open(str(dst)+".gz","rb") as src, open(tmp,"xb") as out:
   while chunk:=src.read(1048576):
    size+=len(chunk); assert size<=int(row["stamp"]["size"]); h.update(chunk); out.write(chunk)
  assert size==int(row["stamp"]["size"]) and h.hexdigest()==row["sha256"]; os.link(tmp,dst); os.unlink(tmp)
 except BaseException:
  tmp.unlink(missing_ok=True); raise
 print(name,size,h.hexdigest())' "$CUSTODY"
```

The connected owner requires original release authority and normally builds MCP and Hub through their owned snapshot producers, retaining and comparing actual completed compiler capture and publication. Existing old-cut native binaries are not a same-cut proof. `run-fresh` captures its own release source, publishes the trusted catalog and runs the two peers; it explicitly rejects a caller-supplied `PDF_CONNECTED_SOURCE_ROOT`. Those paired variables are for activation only. Full recipe and downstream formal acceptance arguments are in `connected-cut-activation-1216.md`.

The owner seeds two ephemeral local password accounts and requires distinct authenticated sessions; no external credentials are needed. Its peer probe reserves 3,072 MB under repo capacity. A current managed Chromium canvas run succeeded in `20261216T043030668Z-76171-nus8zj`; this is browser availability evidence, not a connected-journey verdict. No server, build, storage restoration or process change was started in this audit.

Managed run `20261216T111717188Z-32908-mtldr9` independently streamed both compressed payloads again. Space matched the declared 162,116,112 bytes and SHA-256 `ec420daf409a9d4a20260452d24728ffdc4a573c900a4baa7823ea3ef7df1a88`. Stdio matched 246,760,330 bytes and `b476a65cb422c0dd4b59a768383885ae7849adc0ca1a7d21019f192d83d6111a`. Both files remain compressed while the replacement playground owner waits for memory admission.
