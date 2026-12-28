# Standalone IFCZIP input

[buildingSMART's IFCZIP implementation agreement](https://standards.buildingsmart.org/documents/Implementation/IFC_Implementation_Agreements/CV-2x3-154.html) requires a single root IFC or IFCXML document. This path accepts the STEP `.ifc` variant. The [PKWARE ZIP specification](https://pkware.cachefly.net/webdocs/casestudies/APPNOTE.TXT) defines the byte layouts used for local and central records, the end record and optional streamed descriptors.

The prototype reader uses bounded Blob reads for the directory and validates the one member's root name, compression, entry type, lengths, checksum and agreement between physical records. Stored data stays a Blob slice. A browser compression stream handles method 8 in bounded chunks with cancellation and progress. The limit is 256 MiB of decompressed source. This path does not extract files to the filesystem or add a runtime ZIP dependency.

Independent fflate archives and extraction verify stored, deflated and streamed descriptors, filename and payload fidelity. Negative vectors cover multiple members, nested or non-STEP input, changed bytes, a declaration above the inflation limit and cancellation. The first core pass is in `20261227T072153721Z-76110-t3gv2a`.

The combined archive, source-retention and navigation test passed against frozen r38 in `20261227T072548763Z-1496-0hidmr`. The direct Pages checkout passed the IFCZIP browser workflow after publication in `20261227T073140121Z-20138-7sba9l`.

The export path uses the same admitted IFC bytes as raw download. Browser raw DEFLATE and a bounded streaming CRC produce an IFCZIP with one UTF-8 root member. It stores the model directly if compression does not reduce size or the host lacks raw DEFLATE encoding. Independent fflate extracts the exact expected bytes for both methods. Cancellation triggered by mid-stream progress returns no archive. The neutral corpus and existing framework ZIP test passed `20261227T074637995Z-89573-kgyhmd`. The r44 Chrome workflow writes, extracts independently and reopens the edited IFCZIP in `20261227T074644603Z-89822-zy3zyc`.
