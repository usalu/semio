# Operation completion notice identity

The strict Shell audit `20261227T001440086Z-73814-bja7bm` found spawned and contributor completion callbacks calling the refusal notifier without the instance and operation identity. The omitted values caused quiet/settling lookups and the fault-subscriber check to address `undefined`, so a background refusal could reach the user as an unwanted notice.

The notifier now accepts the canonical `PluginOperationCompletion` and reads its receiver and operation directly. All three subscription paths use that single function; no separate parameters can be forgotten.

The language-neutral `🔣️quiet.json` fixture drives the mounted React hook through primary, spawned and contributor subscriptions. It verifies quiet suppression, that another operation still shows its notice, and real `settleOperationFault` behavior with and without a shell fault subscriber. The actual React Testing Library harness reproduced a spawned quiet notice before the change, run `20261227T001855254Z-95420-l9on6g`; the final run `20261227T002036529Z-3738-wfxprk` passed 14 assertions. No full Shell typecheck or served/native test was run in this lane.
