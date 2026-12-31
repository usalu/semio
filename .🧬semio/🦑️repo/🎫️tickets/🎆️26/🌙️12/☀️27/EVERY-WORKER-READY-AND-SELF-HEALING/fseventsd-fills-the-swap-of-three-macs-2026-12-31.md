# 🧠️ `fseventsd` fills the swap of g1-m11, m15 and m16 (31 December, 19:33; read only)

**Answer.** The macOS service that reports file changes holds 19.5 GB on g1-m11, 15.4 on m15, 12.3 on m16, counted with its swapped part. No other of the 16 Macs counted has it above our guard's mark of 4 GB. So their swap is full, the gate refuses new requests, and the new tool is not taken over.

- **Measured:** each Mac's own guard, `memory.json`, field `daemons` (`top`, mark 4,096 MB); the list `others` shows only the resident 2 to 4 GB.
- **Known cure:** `sudo killall fseventsd`; macOS starts it anew. On the hub on 4 December: 5.8 to 9.1 GB before, 4 to 10 MB for hours after. The guard tries it itself (`🩻️system-daemons`, `sudo -n killall`) and is refused: no permission without a password.
- **Not proven:** that today's native sync process survives it. Its watcher has one stream on the whole tree (`👁️watcher/🍎️fsevents/🦀️.rs`); I found no word there on what happens when the service goes away.
- **Trial first on g1-m12** (sync switched off on purpose, process running), then m16, m15, m11. A person with the password, the user's yes.

## What makes it grow: not known. Ruled out by comparison
The repeated copies of the sync (m18 and m21 copy most, healthy; m11 sends nothing, worst), the time since the Mac's start, the ChatGPT app alone, the number of our scripts alone.

## `restart-replica` instead? No.
- Gain: the sync takes 3.0 GB on m15 and 3.4 on m16; freshly started ones 2.2 to 2.8 (m03 after 2 h). So about 0.3 to 1.2 GB, against 12 to 15 GB of `fseventsd`.
- Price: m03 restarted itself today at 17:34, a sending Mac with about 2,200 waiting files. Since then it sends nothing.

## `end-orphans`? Cannot do it.
Its allow list names one single script (`🔐️consent/🚧️blocked/🔎️child`) and the uploader; `cargo` requests are not in it.
