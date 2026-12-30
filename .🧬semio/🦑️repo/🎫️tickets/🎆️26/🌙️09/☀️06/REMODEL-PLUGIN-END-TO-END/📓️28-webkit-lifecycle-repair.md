# WebKit shell lifecycle diagnostics

Shell sessions now retain up to 32 timestamped page crash/close, context close and browser disconnect events, and the journey report includes that timeline. A newly created context is closed if setup or page creation fails before session adoption; a caller-supplied context and an adopted session are not closed by that failure path. Browser listeners are disposed on explicit session close or disconnect.

Deterministic EventEmitter tests and a neutral JSON fixture cover event order, bounded retention, listener disposal and the three ownership cases (2 tests passed). Both harness entrypoints passed Node syntax checks. No browser was launched; the prior WebKit failures remain undiagnosed until a fresh gate is run.
