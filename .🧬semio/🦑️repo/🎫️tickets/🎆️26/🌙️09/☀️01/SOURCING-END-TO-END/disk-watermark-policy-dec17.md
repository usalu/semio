# Disk Watermark Policy Contract

The live authored policy declares `admission.hostEmergencyBytes` as 4 GiB and includes `floor` and `images`. The closed schema omitted these fields; the actual repository preflight failed with `/admission/hostEmergencyBytes is not allowed` in run `20261217T065157707Z-72292-njdfag`.

The schema restores the missing sections and the explicit TypeScript policy type describes them. The policy itself is unchanged. The two retained schemas agree on the section definitions; the live authored sparse-image entry is identity-only, so its closed item schema follows the live policy instead of the retained cuts' backing and mount fields. Additional fields remain prohibited.

The language-neutral cases in `disk-watermark-contract.json` and the independent Draft 7 `jsonschema` runner in `disk-watermark-oracle.py` cover the authored policy, the 4 GiB value, missing and negative emergency values, and unknown fields. They have not yet run: the live repo door is recovering its missing dependencies. MCP capacity status returned successfully through its existing loaded server with disk null; it does not constitute a live disk-policy preflight. Run the oracle and an actual live capacity preflight after the dependency owner completes.
