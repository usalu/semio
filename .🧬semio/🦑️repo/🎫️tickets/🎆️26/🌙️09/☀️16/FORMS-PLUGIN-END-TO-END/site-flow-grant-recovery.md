# Snapshot grant source recovery

The shared site-grant arrived independently and matches m14, m20 and m02 signed bytes (SHA-256 ed23e39d3eb97be5ce9f139e503cab097970d38a493e95bd2e011888498129e9); live validation 20261228T093320129Z-65330-drcqu8.

The snapshot flow-grant likewise arrived independently as SHA-256 cdf343416d8374d5c5f3b51d87e3a07faa01e76ff3409e4a837c4c48542a33d3. Its importer, source, and schema match signed m20 (receipts 20261228T093338847Z-65999-5szwf1 and 20261228T093504268Z-69484-68cm1k); direct live module import succeeded 20261228T093535892Z-70662-1u1pho. The snapshot caller imports its issuer and environment constant.

A different peer cut (m14, m17, m03) has child c95d55be45278de96f99d956d161db44634f78695a8aae29b38eaf47a4c60592, accompanied by schema fc78d3bc8a0aa5d04b46bdb3a0f8ddf3b1a419a240cfcb8c83b72edd5793b81e. Live schema a7d5ea445f4f3bb6900e07dc9474662634ccdd7831fd76e9c626a278fb88aa42 lacks that cut's FlowReceipt definition; it must not be mixed with the newer child. Receipt 20261228T093449970Z-68806-e35flk compares the schemas. No production files were changed in this audit; a direct import does not establish a successful Forms launch.
