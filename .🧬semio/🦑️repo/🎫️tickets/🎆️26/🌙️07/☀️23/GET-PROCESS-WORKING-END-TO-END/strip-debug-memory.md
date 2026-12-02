# Strip Debug Memory

The stripping walker returns the original input view when no bytes change, including nested components. Changed inputs collect source slices and rewritten headers and allocate only the final output buffer. Embedded section length encodings remain canonical, as before.

Four language-neutral hexadecimal fixtures cover clean and stripped cores, changed nested cores, and a noncanonical nested section length. The focused Node check passes all four fixtures, verifies input-view identity, and uses the independent WebAssembly engine to verify custom-section removal and execution of an exported function. The pinned repository Bun passed all six tests and 22 assertions. The implementation and tests passed the strict TypeScript check with the repository settings. The Node check is `node <ticket>/strip-debug-check.mjs` from the repository root.
