# After the restart of 2026-12-25: order of work

1. `python3 -I ~/.l/rs/restore-after-restart.py` (raster-build runs it; about 15 minutes, estimate, never tried on the real data).
2. DWG builds first (libraries, link). They announce the end of their link.
3. raster-build: freeze 06:09 (859 rows, in `~/semio-raster-l2n-backup`; compare the restored l2n with THAT manifest; if `check-l2n.py` shows differences in the restored l2n, take those files from `~/semio-raster-l2n-backup`): content's load check, type check, component (1 GiB maximum), describe, page, pack, serve on 6196. A patch that does not compile is repaired within minutes or taken out.
4. raster-site on 6196, in this order: 4 MP import, flatten, merge down, export, reload (the lost document); two 4 MP photos; cancel at the start, middle, end and import again; full-document notice; quick strokes; 15 minutes of mixed work.
5. Next freeze: baseline JPEG streaming (24 and 48 MP), partial texture uploads, notices that stay, source link, Limits page.
6. Load check, clean release run, acceptance of exactly that package, copy to the user's folder, landing in live, ticket.

Waiting for the user: the public source address (`github.com/usalu/semio` is prepared).
