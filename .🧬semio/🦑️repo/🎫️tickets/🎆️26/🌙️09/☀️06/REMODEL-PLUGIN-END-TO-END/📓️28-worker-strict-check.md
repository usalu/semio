# Worker strict check

The managed standalone strict TypeScript check of `🏪️store/👷️worker/🟦️.ts` initially reported one UI diagnostic: the chrome clearance helpers declared a broad `React.CSSProperties` return, although their actual `maxWidth` is always a string. Their return types now describe their actual left/right pixel offset and string max width.

The same worker-root check completed with exit 0 and no diagnostics (run `20261228T061708916Z-67741-l5drtg`). The focused keyboard suites also passed 51 tests.
