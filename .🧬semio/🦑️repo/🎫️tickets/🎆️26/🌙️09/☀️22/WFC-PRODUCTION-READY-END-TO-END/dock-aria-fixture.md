# Dock ARIA fixture

Restored the missing language-neutral fixture with the two expected tab names and axe rules for tab relationships, valid ARIA attributes, button names and nested interactive controls. The focused dock ownership, keyboard, drag and axe test passed through Vitest/jsdom. A direct full-file run passed seven of eight tests; the separate drop-place test failed because the bare jsdom invocation lacked ResizeObserver. Vitest also picked up three cached replicas. No native build was started.
