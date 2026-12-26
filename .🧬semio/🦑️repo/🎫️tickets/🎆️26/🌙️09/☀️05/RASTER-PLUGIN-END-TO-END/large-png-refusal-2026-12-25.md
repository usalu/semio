# 4000×3000 PNG kills the plugin (read on l2n; cause not yet known)

**Message.** `step demand exceeds what the finite stock can ever supply` comes only from `StepContext::admit_supply` (job context ledger). It does not say which figure.

**Ruled out by reading.** The decoder's buffers: the RGBA output is 48 MB, rows are small, the DEFLATE history 32 KiB, and JPEG of the same pixels passes with larger coefficient planes. `whole-release` asks at most one buffer (48 MB < the browser's 64 MiB release).

**Not proven.** The difference to the passing cases is the **file** size (8.4 MB, about 11.2 MB as a data URL; 4.2 MB passes), so I suspect the command's receiving rather than decoding.

**Two ways to decide**
- `supply-refusal-figures-on-l2n.patch`: the refusal now names demand and stock per axis (compiles; only the ledger crate checked).
- Import a JPEG of few pixels but a file of 8 MB or more. If it dies too, it is the file size.

**Refusing instead of dying** needs the limit first; not done.

**3000×2000 PNG, 23.8 s against JPEG 11 s:** not analysed. 1000×1000 is nearly equal (3.7 s and 3.2 s), so the decoder is unlikely; my guess is the four times larger file going through receiving and base64.
