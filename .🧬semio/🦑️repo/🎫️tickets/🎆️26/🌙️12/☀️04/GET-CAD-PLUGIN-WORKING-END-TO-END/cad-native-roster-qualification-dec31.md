# Exact native CAD roster through Pages qualification

31 December 2026. A self-consistent Pages manifest could previously substitute an extension while leaving the separately pinned primary CAD core untouched. The full qualification now requires `--native-roster=<proof>` from the exact selected model and browser publications. The 30-gate receipt is version 4 and records the roster file SHA-256. Promotion requires that same proof, independently rechecks it against the stage, and passes the exact verified Pages file receipt to the existing re-pack and install gate.

The [native roster schema](production/cad-native-roster.schema.json) contains the frozen source cut digest and each selected component's lock SHA, component receipt SHA, raw model SHA, and complete list of canonical post-optimization browser WASM core paths, byte counts and hashes. The Python verifier requires exactly the five canonical components and verifies their selected bytes. Official release gzip also checks the packed component receipt against the frozen producer pin and checks that its selected transpile rows equal the external roster. The raw fallback checks every external core digest after decoding or reading the exact packed bytes. It can qualify only if fallback processing preserves the browser core bytes. Named diagnostics retain the existing unpinned inspection mode and cannot produce a promotion receipt.

Qualify with `production --qualification-receipt=<new-path> --native-roster=<proof>`. Pass the same `--native-roster=<proof>` to `promote-qualified-cad.py`.

The independent Node zlib and Ajv fixture suite passed 13 cases `20261231T170237634Z-19815-50sizb`. It demonstrates that a coherent replacement of a gzip extension, a changed gzip component receipt, and a substituted direct raw secondary core each pass self-consistency inspection but fail the native proof. The 20-case transport suite also passed `20261231T170237634Z-19814-jhu20x`. Bun qualification passed all ten cases, and independent SQLite promotion verification passed `20261231T170127468Z-15985-3z3ssa` and `20261231T170127462Z-15987-pwyxo4`. No browser, native build or real Pages mutation was run.

## Managed roster collection

Use the strict cut and a new path in the ticket generated folder. The collector reads each owning Cargo lock from the pinned cut, independently verifies each raw model and frozen source ledger, and checks its complete browser receipt, semantic descriptor and measured post-optimization cores. It rechecks all five heads and receipts before atomically writing the new roster file.

```sh
repo tools exec --light bun -- "$ticket/production/collect-cad-native-roster.ts" \
  "$source_root" "$source_sha256" "$native_roster"
```

With a portable model received from the registered model export, append `--exported-model=component-id=/path/to/model-export` for that component. Managed browser module evidence is still required by this mode. The strict qualification and promotion commands both take the same `--native-roster="$native_roster"` argument. The guarded handoff keeps the 30 browser gates and hashes the independent roster into the version 4 receipt.

The producer and existing adoption/qualification tests passed 14 cases through Bun and Ajv in `20261231T170327461Z-22630-oxdiy1`. The current-cut invocation failed closed at its absent Core model head and produced no roster (`20261231T170334545Z-23010-rz3xgb`). Current production browser qualification is pending.

When the Products image has detached, add `--raw-export="$private_raw"` and supply every portable exact model through its `--exported-model=component-id=/path/to/model-export` option. Use the private owner-held raw export produced by `repo dev browser-pack cad … --raw` and preserve its sibling JSON receipt. This mode checks the raw export against its closed owner identity and independently verifies the same frozen models and actual decompressed component cores. It rechecks the export inventory and all model heads before publishing the roster. A mixed or missing artifact yields no accepted roster. The combined fixture suite passed 27 cases in `20261231T170927296Z-41065-js0mwx`. [Portable raw evidence](cad-detached-raw-roster-dec31.md)
