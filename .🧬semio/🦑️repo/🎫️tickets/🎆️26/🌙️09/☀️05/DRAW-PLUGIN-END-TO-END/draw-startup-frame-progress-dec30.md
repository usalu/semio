# Draw startup download paints progress once per frame

The first-launch download updated the progress panel synchronously as byte milestones were crossed. A burst of four updates performed four separate panel renders before a browser frame. The panel also continued to say Downloading while the final bytes were undergoing verification and storage.

The boot module keeps the latest byte count for the next browser frame and switches to localized verification copy once the byte count reaches the inventory total. Cancellation, online opening, failure and completion discard any scheduled paint. Transfers, verification and storage do not depend on the browser scheduling a paint.

- The original module performed five renders including the initial state for a four-update burst before the first frame. Red run `20261230T042724126Z-41619-8gmfsy`.
- Independent Node ran all three deterministic frame, cancellation and completion cases. The full Bun startup and worker suites passed 172 tests. Runs `20261230T042809199Z-65594-iwsa8g` and `20261230T042842857Z-88495-j7lyk2`.
- The Vite-built fixture passed release identity, digest-pinned promotion, installed-byte verification and connected packaged boot/worker recovery. Run `20261230T042809307Z-65588-oftuv5`. This is evidence for frame scheduling and packaging, not a startup timing measurement from a full production browser.
- The current native build and Chromium checks remain in host admission.
