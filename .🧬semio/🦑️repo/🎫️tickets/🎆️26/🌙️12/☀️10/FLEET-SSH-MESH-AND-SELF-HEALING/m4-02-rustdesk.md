# m4-02 (g1-m07) Not Reachable Over RustDesk: 2026-12-15 23:35

- **Identity:** `ueli-workstation-mac-mini-m4-16gb-256gb-02-lan` is 192.168.178.81 (MAC 1c:f6:4c:5c:39:a0), fleet origin g1-m07.
- **The machine is up:**
  - ping answers in 1 to 4 ms; mDNS resolves the `.local` name;
  - its replica daemon attests every few seconds (code 4c882fa6, moved off the old native binary 5b809c tonight);
  - it is applying a backlog: about 407k events, 92k left at 23:32, stage `apply`.
- **The 30 W draw** is consistent with that sustained apply; an idle M4 mini draws about 4 to 7 W.
- **Nothing listens on the RustDesk ports.** 21115 to 21119 are closed on .81. 22, 22977, 5900, 445 and 548 are closed too: no mesh yet, no screen sharing, no file sharing.
- **RustDesk here is self-hosted** (`rendezvous_server = 192.168.178.32:21116`, relay `192.168.178.32`), with hbbs and hbbr reachable on the homeserver. A peer shows up only while its RustDesk process holds its registration with hbbs. With closed direct ports, "not reachable" therefore means the RustDesk service on m07 is not running, not registered, or not permitted to capture the screen.
- **Not verifiable from here:** there is no key-based access to the homeserver (`Permission denied (publickey,password)`), and m07 has no mesh yet.
- **Next:** m07 is on current code. `🧰️scripts/restart-when-caught-up.py` orders one plain restart once its queue is at most 100 events, so the fleet-mesh sidecar starts. Then `repo fleet mesh call g1-m07 status` and `log` give a read-only view of the machine.
