# WGPU mounted resident sentinel

The mounted WGPU recipe uses the authored `residentSentinel` to select an independent singleton group, load it if absent, and record its opaque committed handle. The check compares that identity after the target group pre-clean, cancellation, load, reload, and unload; its ordinary subsequent group recipe performs cleanup. Worker and document continuity checks remain active.

The focused identity test uses object reference equality as an independent oracle and checks preservation, replacement and removal. Run `20261229T154922591Z-97053-4ay4pt`: 1 passed, 11 assertions. The mounted browser scenario has not yet been executed; it depends on the shared recipe and live managed publication.
