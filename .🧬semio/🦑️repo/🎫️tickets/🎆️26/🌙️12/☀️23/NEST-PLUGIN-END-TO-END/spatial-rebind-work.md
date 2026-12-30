# Spatial problem replacement work

The 3D session uses the existing engine to apply a new problem with the same seed. It now avoids copying the old placement map on that path. A changed seed or missing engine still warm-starts a replacement, and that path builds the new problem once. A base edit already delegated to the preparation caller performs no replacement work at this point. Held rows are still reconciled under the existing session rules.

The five-case fixture compared the actual session routing method through instrumented model and engine ports with independent SQLite. That covers work routing and hold restatement calls. It does not measure renderer latency or change the synchronous geometry build into a streamed replacement. The refused-model fallback can still validate again to obtain the existing refusal display.
