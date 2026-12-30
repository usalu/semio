# Draw recovers failed startup styles

Startup used to finish after a failed stylesheet request but leave the broken link in place. The editor could mount without its styles and require a reload after a transient hosting failure.

Draw now replaces a failed link once, keeping the original stylesheet attributes and position in the document. Further failures wait for a browser online event rather than retrying continuously. The startup wait still ends when initial styles settle or the existing deadline expires. A retired page does not retry its old styles.

- Both original controlled scenarios failed before the patch because the rejected link was never replaced. Run `20261230T045621437Z-94351-jr98d4`.
- Independent Node and JSDOM passed three cases. One uses a loopback server that returns HTTP 503 first and then supplies a stylesheet that changes the document's computed style. The other cases cover preserving attributes, reconnect-only retry after a second failure, and retirement. Run `20261230T045712794Z-22078-4guyx9`.
- The full Bun startup and service worker suites passed 185 tests. The synthetic Vite-built release passed exact identity, digest-pinned promotion, installed-byte verification and packaged boot/worker recovery. Runs `20261230T045726819Z-29073-6gxhfh` and `20261230T045726809Z-29072-6ajhg7`.
- A separate mounted Draw Library run could not collect tests due to a shared React host-port import of a missing solid-cut preparation module. Repo blocker `g1-m10-1079`, Vite run `20261230T045642724Z-6182-15tlz6`. The current native release and live Draw browser check remain in host admission.
