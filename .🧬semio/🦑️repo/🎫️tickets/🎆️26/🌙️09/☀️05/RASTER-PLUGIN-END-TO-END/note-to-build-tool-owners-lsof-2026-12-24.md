# 🔒️ A hung `lsof` reads as "image held" (found 2026-12-24)

**Symptom.** `repo run …:session-raster` in a fresh checkout failed twice after about 125 s:
`Image …/.cache/b/g/fixed.dmg is still attached or held by another process after 125 s; it was not resized`.
Nothing held the image.

**Cause.** The group server's network drive (`/Volumes/semio-store`, NFS) was dead. The holder query in
`🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🔁️detach` runs `lsof`, which
stats every mount and hangs on the dead one. The query therefore never answers in time, and
`🟦️.ts` treats a failed or timed-out query as "held" (`catch … return true`). Resident services logged
`graph:slice-worker remains active on lsof (shared, 20 s)` while this happened. Trying again cannot help while the drive is dead.

**What should change.**

- A query that times out or fails must not be reported as "held". It is a third answer: "could not look".
  Refusing the resize then is right; the message must say so.
- The message should name what it waited for (the program, its arguments, the time limit, the drive it hung on if known).
- The query should not depend on unrelated mounts: `lsof -b` (no blocking kernel calls) answers at once, but cannot take a
  file argument, so the listing has to be filtered by path.
- `🧰️framework/🔨️modules/🏃️process/💿️image-detach` names `/usr/sbin/lsof` with an absolute path and has the same exposure.

**Workaround used for the website build only** (no source changed): a stand-in `lsof` first on that build's `PATH`
(`site/lsof-shim.sh`). It really lists open files (`lsof -b`, 30 s limit), answers "held" or "free" from that list, and
exits 2 when the listing fails or is incomplete, so a failure never counts as free.
