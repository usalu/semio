# Sourcing local-site release configuration audit

Read-only source trace; no release build or browser run was performed.

- Sourcing contribution declares its ordinary Vite config and no release override. The wrapper imports its actual site JSON and passes it to createFrameworkOsDevConfig. The declaration sets staticLocalStorage true and requiresWebGL2 false.
- The native browser-site distribution selects that contribution config for release, derives shell environment from the site, and sets SEMIO_STATIC_SITE=1 for local-site builds. The Vite configuration uses the site directly for both boot requirements and browser-store defines. Shell environment carries equivalent flags for paths using environment.
- The destination command uses publishStaticSiteV1: it reads the built distribution, rewrites HTML metadata/base and adds registration, worker and manifest, and copies other built files byte-for-byte with digest verification. No code in that publication path sets boot requirements or browser store.
- The separate generic release Vite config still uses the environment for boot requirements. It is not selected by this Sourcing contribution; the shell environment supplies the optional-WebGL flag if a release config uses that route.
- Evidence limitation: source tracing and prior unit/runtime proofs do not establish that the specific current strict receipt was produced from these inputs or that the published destination serves those bytes. A fresh exact release and destination run plus receipt/destination digest and browser behavior checks remain necessary for that claim.
