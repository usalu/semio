# Graph admission identity import

The graph loader imported `admissionIdentityV1`, but the actual admission-memo module did not export it. The resulting module-load failure blocked the native MCP launch. The existing journal observation digest includes the admission and its observation rows; an admission-only identity is insufficient to decide that a stale memo needs no rewrite, because an equal admission can be supported by different current observations.

The missing import and that admission-only skip were removed. The existing graph path now writes the newly captured memo whenever its original selected/scope/capture conditions require it, so current observations and owner facts are persisted even if the admission data happens to match. No new identity, permission or bypass was introduced.

The original focused test first failed at module import. The replacement neutral fixture exercises the actual parsed production publication guard, including the stale/same-admission case, and independently checks the decisions with Ajv and SQLite: two tests and eighteen assertions passed. The real graph loader module also imported successfully. No heavy build or live MCP startup was run.
