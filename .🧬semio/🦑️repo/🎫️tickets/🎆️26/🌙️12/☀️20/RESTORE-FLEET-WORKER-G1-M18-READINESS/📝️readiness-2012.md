# Readiness at 20:12 UTC

The active readiness loop reported dependencies stage 3/6 and a green promotion/adoption refusal marked unrestorable. The current trampoline source still hashes to bf5057cd25dbb9d57eb02578179684ed9e13c530a1763601334ea1a694cfed3a, so the identified incoming busy-promotion fix has not yet been applied. The latest parsed replica status reported 12,229 incoming items. An earlier unparsed status value of 10,685 was the skipped-item total, not the incoming queue. The recovery guard remained live and continued holding 475 directories; two rounds were older than two days. The local host name remained Uelis-Mac-mini-4 and HostName was unset.

The status command and replica guard remain live. Continue polling their existing handles rather than restarting them. Do not copy the queued source over the checkout or relax signing verification.
