# Omitted stage source recovery

Promotion failed on missing build/omitted/🟦️.ts. The live stage-run caller was byte-identical to both m01 and m02; those peers agreed on the module and its policy/schema. Restored create-only the exact module (098dd35d1edac7a27baa7602a389f6231bbfafd42eb21ed8e8730ee1bdfd3a8b), policy (0f1c72dbc6a80d93bcbece582d50bbac019f081842c552eaa0f30f187baa21cf), and schema (821b54fb6f209efb57c24512c83d81d6d23e3b5a53a8f4e4c791c72a60a1bb13). Direct import passed receipt 20261227T115926880Z-96720-05luuj.

The stage-run direct import also exposed the missing authored clone module, restored create-only from agreeing m01/m02 (2f9cde7d5f827f5c0d1ceff9aa6e20e3ceaeebf1435c0a5679afbe9649036c71). Residue and clone schema appeared concurrently and independently matched both peers; they were not overwritten. Direct stage-run import passed 20261227T120306666Z-6735-v2ft70.

The existing pool test required three missing exact peer companions (scene, JSON fixture and Python oracle), restored create-only. Its 13 tests passed including independent Python fixture oracle (20261227T120401058Z-8935-plx6jd).
