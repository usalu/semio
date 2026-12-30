# Preserve accepted files when a ZIP entry is refused

The mounted PDF output bundle has separate empty, single-file and archive states. When a second file arrives, it builds the archive privately and replaces the single-file state only after both entries are accepted. A refused second entry leaves the original file available for a direct download or a later retry. An existing ZIP still appends only an admitted entry.

The ZIP writer also checks the UTF-8 name length, raw length, offset and entry count before compressing an entry. A test instrumented the compression boundary and reproduced one discarded compression for an oversized name in 20261228T100320093Z-22200-aifn9z. The reordered writer refused the name with zero compression calls in 20261228T100334374Z-23430-atwmwd.

The exact output bundle and ZIP header logic ran with a stored DEFLATE stand-in to isolate archive ownership. Python's independent ZIP reader verified entry bytes, CRCs and order across five neutral cases. The earlier bundle incorrectly returned a one-entry ZIP when a bad second name was rejected (20261228T100200973Z-14996-dxk2v9). The updated bundle passed the single-file preservation, retry, existing archive, ordinary single-file and empty cases in 20261228T100241044Z-18451-hsyks2. The full runtime download pipeline and actual browser PNG refusal still await the fresh candidate.
