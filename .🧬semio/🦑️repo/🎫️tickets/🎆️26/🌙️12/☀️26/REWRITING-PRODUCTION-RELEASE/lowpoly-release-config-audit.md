# Lowpoly release split audit

Live contribution preflight `20261228T103157604Z-72320-edmjvd` found the missing Lowpoly `📦️release.ts`. The live contribution declares that path; its existing development config also imports `lowpolyViteOptions` from `🧩️common.ts`, which is absent. Both missing files were absent from retained lanes repo-1 through repo-4.

Authenticated fleet mesh reads of g1-m01, m02 and m16 were attempted but did not answer within 15 seconds; timeout does not establish peer absence. The instructed local wrapper fallback requires the current shared helper to exist, so no release wrapper or helper was guessed and no product file was changed. The full preflight remains red until both inputs are available and rechecked.

## Authorized deterministic repair

The coordinator broadened the repair to both files and identified retained `repo-2`’s complete Lowpoly config (SHA-256 `eb08b6ed7e2a49fc58a50754f7f1cec8f661a875de2c85353d9e356503d3036b`) as the source for the options expression. After verifying the live declaration, site engines, browser entry and existing relative inputs, extracted that expression with unchanged local imports into `🧩️common.ts`; added the framework release factory wrapper `📦️release.ts`. Both paths were exclusively created.

Focused test `🧪️lowpoly-release-recovery.ts` compared the options expressions using the TypeScript AST printer, parsed all three entry files and resolved seven direct imports, and checked the declared release path using both the repository validator and Ajv (`20261228T103746904Z-94466-1kgqa1`). The full live contribution loader then passed 29 contributions, 17 sites and 40 asset references, zero errors (`20261228T103746904Z-94467-37adrf`). No full build or transitive-link claim is made.
