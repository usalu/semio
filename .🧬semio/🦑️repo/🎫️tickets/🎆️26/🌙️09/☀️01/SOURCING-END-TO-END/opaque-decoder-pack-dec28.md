# Opaque decoder packing — December 28

The managed packed Draco browser fixture decoded its triangle twice, terminated all three workers and rejected the malformed case without page errors. It then found byte drift in a declared source-backed decoder script. The packer prepended local route code to every JavaScript file, and release versioning separately rewrote URL-shaped text in every released script.

Both operations now consult the existing exact `opaqueDistributionScriptV1` matcher. Declared source-backed scripts keep their original bytes; generated decoder clients and other application scripts still receive route injection and URL scoping. The release marker refusal remains before the opaque check, and original bytes still feed release identity and subsequent publication validation. The matcher uses the authored distribution layout rather than a blanket decoder-directory exemption.

The coordinator ran the live publisher fixture, which checked byte equality for a declared Draco wrapper containing a rewrite-shaped URL and verified an ordinary application client is still rewritten: two assertions passed (`20261228T040333335Z-23641-gi5a6z`). The independent managed test request was cancelled before a usable verdict after the final change. The managed packed browser acceptance is being rerun by the coordinator.
