# WGPU Viewer frame retirement

The component close host used the live frame session as its completion signal. The bounded retirement ladder clears that session and yields before clearing its presentation-generation marker. The host could claim and close the surface during that gap. After the close, a new input generation found the stale marker with no session to retire and returned a pending frame without progress.

The host now waits for the full frame event terminal state before it claims the external surface close request. This preserves the existing close wake and lets the same original business source admit the next presentation generation. The Rust fixture covers live work, the intermediate marker-only state, and fresh presentation after retirement. The SQLite model and source check failed before the host change and passed afterward. Native and Chromium verification remain pending.
