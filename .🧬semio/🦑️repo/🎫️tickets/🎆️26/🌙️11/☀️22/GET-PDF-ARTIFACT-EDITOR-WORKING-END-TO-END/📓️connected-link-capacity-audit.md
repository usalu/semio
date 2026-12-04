# Connected Link Capacity Audit

Read-only fleet and capacity preflight on December 4: a 16 GiB host had roughly 3.0–3.3 GiB available, 5.8 GiB swap in use, pressure warn, and an enforcing warden. Five grants were active; no fleet workers were ready, and 16 were working. Fleet reported no current offloads and prior infrastructure and no-idle-machine fallbacks. These observations do not support admission of the approximately 6554 MiB physical headroom required by the recorded final link.

R28 records the supported retry, the retained source and activation, and the absence of the old qa62496 lane. Managed unit-cache hits remain possible but unproven. Its offload and remote unit-cache settings are disabled; a final-link offload route was not established. Wait for actual headroom and the existing owner rather than changing gate estimates or asserting cache availability.

`repo remote-execution status` unexpectedly initiated source admission and remained active after 30 seconds; it was not stopped.
