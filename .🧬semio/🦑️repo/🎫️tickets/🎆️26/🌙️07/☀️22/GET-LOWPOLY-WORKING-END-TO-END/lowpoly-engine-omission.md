# Lowpoly release engine omission

The staged `k` release includes a 39,581,511-byte NodeGraph Wasm engine as well as the 4,428,908-byte Surface engine. Its loader comes from the host Wasm bindings registry. The Lowpoly contribution declares `omitUndeclaredGraph: true`, but Lowpoly's Vite options did not pass that setting to the shared release builder. Consequently the engine omission plugin retained Graph, even though the site declares only Surface.

The Lowpoly Vite options now forward the contribution's flag. The change leaves the shared builder and other variants unchanged, and an explicitly selected Graph remains available. The live and staged option file both have SHA-256 `8f77f67b34362ff247aabe8473d75a73bbe9ed2ce6b616c02a8cce479feaa396`; the staged guest and existing `k` site were not modified.

The focused Lowpoly test passes against the language-neutral engine fixture. A separate Rollup run using the actual Lowpoly options and host bindings retained Surface and removed NodeGraph. No Vite build was run, so final packaged output still requires verification after the next authorized build.
