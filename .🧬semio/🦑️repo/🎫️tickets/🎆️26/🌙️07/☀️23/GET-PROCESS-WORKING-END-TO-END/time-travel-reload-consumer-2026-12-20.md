# Time-travel reload consumer

The runner imported removed `probeReloadAt`, while the current state facade exports `consumeProbeReloadForPageV1`. The fresh-page listener already uses this one-shot, page-scoped API. The main listener now captures its own page and calls the same API; this prevents a navigation on another active page consuming or misclassifying the expectation. Peers m02 and m21 had identical older runner hashes, so the adjacent current state and fresh-page consumer establish the coherent interface.

The focused regression imports the real runner and exercises page ownership, single consumption and expiry against the live state. It failed before the repair (`20261220T162713136Z-88813-nngpt9`) and passed after (`20261220T162734413Z-89278-cywgkd`, 5 assertions). No browser or compiler was started.
