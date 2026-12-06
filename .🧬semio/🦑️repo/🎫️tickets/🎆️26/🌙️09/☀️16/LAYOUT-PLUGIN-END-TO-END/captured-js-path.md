# Captured JavaScript Dependency Path

The held-source run logged a workspace-candidate rejection for the managed dependency generation's `node_modules/@tailwindcss/vite/dist/index.mjs` after a declared `@tailwindcss/vite` import in React build tooling. The workspace authorizer intentionally rejects `node_modules` as first-party source. Its installed-package mode instead resolves a real installed package to a name/version marker; without that mode, a non-allowlisted package is treated as a workspace candidate. Root package metadata pins `@tailwindcss/vite` 4.3.3. The exact capture caller for this logged failure was not established, so this is not evidence for loosening workspace custody or adding a blanket allowlist.

The active nested command continued to start the graph service, reached `graph: plan answered and verified`, and then began its normal retry for changed inputs. No build, copy or source edit was initiated by this investigation; downstream completion remains unverified.
