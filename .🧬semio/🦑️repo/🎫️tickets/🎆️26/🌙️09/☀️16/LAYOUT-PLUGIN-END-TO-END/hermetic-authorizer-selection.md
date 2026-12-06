# Hermetic Authorizer Selection

The Nx tooling authorizer pair deliberately captures without workspace-installed dependencies. Both real capture entries reproduced the reported `@tailwindcss/vite` workspace-candidate error. The source closure reached Vite through an unnecessary edge: prepared component-cut verification imported the entire playground command solely to read the pure WGPU renderer Cargo selection. That command in turn reached WGPU native entry and React build tooling.

The exact renderer owner and frozen Cargo selection now live in a small standalone module. The held component plan imports it directly; the playground command re-exports the existing function for its prepared consumer and uses the same renderer owner constant. No installed-package policy or workspace `node_modules` guard changed.

Managed 256 MB Bun tests for the neutral selection fixture, its SQLite oracle and the existing held-plan suite passed 5 tests and 40 assertions. The retained `authorizer-capture-probe.ts` reproduced both failures before the fix and afterwards completed both actual captures using their original default mode: runtime 3,121 source files and compiler 3,059. No full graph or build was launched.
