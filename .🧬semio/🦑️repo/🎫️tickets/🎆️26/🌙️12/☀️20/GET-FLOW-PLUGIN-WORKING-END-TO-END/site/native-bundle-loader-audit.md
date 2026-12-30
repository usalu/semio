# Native bundle loader audit

`⚡️caching/🦀️cargo/🗃️unit-cache/🏗️native-bundle/📜️script.ts:9` matches TSX but gives it loader `ts`; JSX similarly receives `js`. The Flow engine failure on NodeGraph JSX is explained by this dispatch. A regression should execute the real bundle hook on TSX and JSX sources and check their output with an independent parser. Neighboring source-closure loaders already distinguish TSX. No compiler or build was launched.
