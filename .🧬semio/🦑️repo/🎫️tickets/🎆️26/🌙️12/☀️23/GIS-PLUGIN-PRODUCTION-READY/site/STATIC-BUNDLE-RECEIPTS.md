# Static bundle and component receipts

The ticket `catalog.ts` renders complete catalog and playground session projections and requires GIS and Stdio in both GIS sessions. A successful `--check` validates the projection, not the presence or execution of the materialized component assets.

`bundle.sh` sets `SEMIO_STATIC_SITE=1`, `SEMIO_ASSET_SERVE_MODE=bundle`, and `S_DATA_DIR=/@browser`. It reads the ticket build environment and the session products. The service worker keeps assembled resource paths and warms them in batches after boot. The offline harness can require GIS and Stdio descriptor/core cache entries with `SEMIO_VERIFY_STDIO=1`. That checks cache presence and does not prove Stdio activation.

The staged GIS component under `~/.g/state` was produced by `materialize.ts`, whose documented scope does not include managed build leases and receipts. Its component receipt exists, but adjacent source, transpilation and independent browser receipts were not observed. The canonical distribution preflight uses managed browser artifact inputs. A supported zero-copy admission of those old GIS bytes into the current live managed product store was not established. The prior linked run's publication custody had ended, as documented in [registry build](REGISTRY-BUILD.md).

For a complete release, capture the desired current source and publish verified browser products before rendering sessions and both variants. A frozen-copy experiment can reuse the ticket's existing state only with its provenance limitation recorded and strict `tests/release-smoke.py <candidate> --require-stdio --channel 28`, followed by real browser and offline checks on the assembled candidate. No Pages files or source were changed by this audit.
