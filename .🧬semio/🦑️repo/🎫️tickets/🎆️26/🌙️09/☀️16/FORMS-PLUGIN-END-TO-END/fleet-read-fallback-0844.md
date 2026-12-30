# Fleet readiness read failure

The why-not-ready owner reports store-unavailable for roster read errors and for bounded-read timeout; it does not expose a specific underlying I/O class. Native selection resolves its store without SEMIO_FLEET_STORE_ROOT and falls back to SEMIO_STORE_ROOT (20261228T084410892Z-34712-vt5mna, 20261228T084419567Z-34997-s5idpx). No credential or network cause is established.

The documented read-only fleet status --json --section=hosts --state=free returned store and scheduler sources OK. Its only free host g1-m12 had 7230 MB available and 18.4 GB disk, but execution was null and findings reported receive-only/unsealed. This host telemetry alone does not establish an enrolled serving compiler worker. No worker, network, credential or fleet state was changed.
