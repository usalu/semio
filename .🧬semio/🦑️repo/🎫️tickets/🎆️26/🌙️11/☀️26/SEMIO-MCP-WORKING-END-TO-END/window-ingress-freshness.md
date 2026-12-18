# Window Ingress Freshness

The native document-selection owner authenticates and attaches a selected document, but does not dispatch an action to a mounted window. The SDK agent preview explicitly refuses window transient publications, so this path cannot honestly carry Writer selection changes or produce a mounted receipt.

The existing shell agent-route regression now checks that a window removed after preview is rejected at prepare and after prepare is rejected at commit, with no action dispatched. It also checks that a guessed window is rejected without dispatch and that re-preparation actually succeeds before the commit freshness check. This exercises the shell route with a test ownership registry; it is not native mounted-window acceptance or proof of a real authenticated native dispatch.
