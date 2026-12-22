# Time Travel Probe State Export

The OS time-travel runner imports `consumeProbeReloadForPageV1` through the public testing state entry, while the implementation already exists in the underlying state owner. The public entry instead reexported the removed `probeReloadAt` binding. The g1-m02 and g1-m21 public entries and state owners agree on the replacement. The restored public entry SHA-256 is `154706a50f93aade70bf848c72b07990a2cb8a0d21bb0eaf67faf68559c001b3`.

A direct Bun import through the public entry checked page identity, one-time consumption, expiration and clearing, passing in run `20261220T161757589Z-73513-508r56`. Peer reads were `20261220T161733327Z-72832-mm8ph5` and `20261220T161733327Z-72833-wiifct`. No browser was started.
