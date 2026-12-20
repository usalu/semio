# GIS model availability for the configured gateway

The authored cache ledger maps the `products` partition to `b/p`. The workspace's `.cache/b/p` directory was absent at the 06:37 UTC check. The configured MCP model reader returns to the native child without installed component models when this partition is absent. A GIS availability attempt would therefore join a model build or require a new one at this checkpoint.

[The GIS inference fixture](gis-inference-success.jsonl) uses the current descriptor's `s.gis.gismap` artifact kind and `s.gis.gismap.inference` service. [Its verifier](gis-inference-success-verify.py) checks actual inference results and events from a staged GIS guest. Discovery alone checks the catalog contract. The model reader admits the installed generation through repository artifact custody and validates its model intent and provenance.
