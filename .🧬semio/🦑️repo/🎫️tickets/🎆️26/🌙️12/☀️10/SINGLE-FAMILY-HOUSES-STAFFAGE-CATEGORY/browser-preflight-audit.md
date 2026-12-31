# Browser prototype startup audit

The prototype imports the checked-in house-viewer adapter, sets the loopback URL and Chrome channel before invoking its subject and oracle, and configures Vitest to include the prototype test. The adapter resolves these environment variables inside each invocation. No specific immediate startup mismatch was established from these files. Browser execution remains unverified.

The adapter import target exists at the resolved path. The audited config is `prototype-browser.config.ts`.
