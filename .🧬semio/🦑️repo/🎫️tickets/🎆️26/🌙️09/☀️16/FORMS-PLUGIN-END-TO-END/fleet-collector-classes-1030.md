# Fleet collector class semantics

Build-outputs collects only old unheld replica-excluded and untracked build outputs or oversized logs; inability to verify tracked/replicated status refuses collection. Cache-images only acts below host reserve; dry run reports oversize-image backing bytes and real collection invokes the worker-owned full cache collector with quiet and lease checks, so preview bytes are not immediate reclaim proof (20261228T103056289Z-3886-0nk1kb).

Implementation is a promotion operation and reports no reclaimed bytes. Its dry-run branch returns before starting the promoter (20261228T103131350Z-4976-3on75q). Implementation-refresh additionally drains and retires older resident services, so it is not an idle-only disk collector. No additional fleet request or mutation was made.
