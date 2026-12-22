# WGPU original frame fault diagnostics

The cce4 run saved the Shooting document and admitted the Projection action to the frame. Transaction 21 completed and preparation reported a successful result. The next reported failure came through the renderer's original native failure channel. These lines establish that preparation completed, but do not distinguish frame-outcome transfer, GPU presentation, or snapshot publication. [Browser transcript](🗑️generated/browser-wgpu/console.txt)

The renderer already sends its retained typed failure packet with the worker fault event. BrowserFrameTransport forwards it as the fourth argument to its fault hook. The current browser host displays only the generic fault text.

The ticket diagnostic listens to the existing frame worker in Playwright. It reports packet length and messages that exactly match static Rust source literals, together with their source files. It does not publish unmatched text or persist the original packet. A mocked worker check recovered a known source diagnostic, excluded unmatched sample text, and skipped unrelated workers. [Diagnostic](wgpu-frame-fault-diagnostic.mjs)
