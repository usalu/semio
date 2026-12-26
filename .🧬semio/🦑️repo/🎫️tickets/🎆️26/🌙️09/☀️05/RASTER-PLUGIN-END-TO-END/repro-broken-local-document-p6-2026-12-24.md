# How the broken localhost document was built (origin http://localhost:58489, p6, 2026-12-24)
The storage (IndexedDB `semio-outbox`, localStorage `semio.os.config`) is already cleared; no export exists.
1. Fresh origin, several page loads until the editor renders.
2. Example combobox -> Demo (load stalls 222/223, gives up after 30 s).
3. Command > Transfer > Import Image: 512x512 flat two-colour PNG (7 KB).
4. Click the layer, `b`, one stroke; undo; redo; `e`, one eraser stroke.
5. `m`, one rectangle selection; Command > Document > Add Layer (Pixel); Command > Transfer > Export PNG.
6. Import Image: 500x500 noise-gradient PNG (0.3 MiB) -> will-not-sync notice, payload-bytes, WorkLimit, actor terminal.
7. Reload(s), then Import Image 1000x1000 (1.2 MiB) -> WorkLimit, actor terminal.
8. Next reload: the replay itself ends the actor (`actor-poll.terminal` before any input).
Photo: x*255/side+n, y*255/side+n, 128+4n, 255 with n=(lcg(seed 12345, a=1103515245, c=12345, mod 2^31)>>16)&15.
