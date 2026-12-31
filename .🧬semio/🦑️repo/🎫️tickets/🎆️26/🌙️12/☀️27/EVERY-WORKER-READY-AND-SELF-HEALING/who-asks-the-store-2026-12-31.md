# 📞️ Who asks the hub's store so often (31 December, 21:50; `store-requests.py 30 2`, read only)

**Answer.** Not the slow publishing. The requests are spread over nearly all Macs, also those whose sync publishes nothing.

- All together 28,800 and 18,100 requests a second in two spans of 30 s (all kinds, not only GETATTR).
- g1-m21, whose round took 192 s and stood in `publish`: 1,534 and 816. Eleven others asked more.
- Rounds of 0 to 1 s and still 1,100 to 2,300 a second: g1-m22, m03, m10, m17, m14.
- Four senders appear only under a host name of their own (`uelis-mac-mini-3` to `-6`), not assigned to a Mac number here.
- Arithmetic: about 142 files on g1-m21 in 192 s are under 1 file a second. For 15,600 requests each would need many thousand.

**Open:** which program on each Mac asks, and what for. A guess only: whatever polls the store at a fixed pace, since the figure is alike on idle and busy Macs.
