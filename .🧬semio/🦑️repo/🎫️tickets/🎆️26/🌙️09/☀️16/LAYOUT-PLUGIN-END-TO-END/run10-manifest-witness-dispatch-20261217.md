# Manifest witness dispatch

Run 10 failed because plugin_exchange called advance_manifest_step without its commit_witness argument. Generic command ingress validates that witness against the command kind, immutable metadata and negotiated capability, then retains it in OriginalCommandExchangeState. The exchange now forwards that same retained field to the manifest receiver, which checks its applicable owner and passes it through to the app action or command. No fabricated witness or transaction behavior was introduced.

A scoped source search found one advance_manifest_step call in the reactor, now fixed. Existing ingress metadata fixture and test cover witness negotiation and fragment continuity. This source repair has not been compiled or run in a managed build; the active run used its previous captured source.
