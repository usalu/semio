# XLSX Mutations Footprint Extraction

Hub snapshot `80e36719d24f` rejected the XLSX base mutations crate at 264,441 bytes against a 262,144-byte source limit. The text mutations module was where source discovery crossed the limit; the footprint is cumulative.

Moved six independent XML and package-part diff helpers unchanged from the mutation component into the existing XLSX OPC diff crate. The mutation component explicitly reexports the same public names. Added the OPC diff crate’s direct XML dependency and updated its dependency edge in all eight applicable Cargo lockfiles. The mutation source file shrank by 8,936 bytes, yielding an estimated 255,505-byte footprint and 6,639-byte headroom relative to that frozen measurement; concurrent changes and a fresh source scan can change the total.

Focused language-neutral filesystem assertions passed for byte-for-byte helper preservation, original exports, provider module wiring, the direct XML dependency, and all applicable lockfile edges. The helpers’ bodies and signatures were not modified. No compilation or broad build was run. A fresh Hub run is needed to verify the current source footprint and build.
