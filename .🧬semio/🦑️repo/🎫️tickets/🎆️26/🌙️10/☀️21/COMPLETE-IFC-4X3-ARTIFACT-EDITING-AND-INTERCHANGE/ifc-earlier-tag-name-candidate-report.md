# Combined earlier-edition Tag and Name candidate

The R139-pinned ticket-only shadow adds optional occurrence Tag and validates edited Name through the shared STEP encoder before mutation. The IFC2X3 formal string remains unbounded; newly entered values must fit the actual 32,767 encoded-byte exchange limit. Name exchange/invalid failures have dedicated English and German messages. The scope and Tag rule audit are documented in `ifc-earlier-tag-shadow-report.md` and `ifc-earlier-tag-feasibility.md`.

Name worker regression: `20261228T164800974Z-23519-yn3ukb`, 9/9. Tag worker and owner regression: `20261228T164811760Z-23894-ifqacd`, 4/4. The independent WebIFC oracle checked actual Tag exports and all unaffected records `20261228T164938856Z-26411-vp178y`. Exact shadow strict TypeScript passed `20261228T164847460Z-25074-s06lm6`.

Raw builds `🗑️generated/ifc-tag-name-a` and `🗑️generated/ifc-tag-name-b` matched all eight assets; ordinary Pages inventory SHA-256 `a7fad282f8c57b72548f59037770f8b8de88f758f0f4dc5056353a2f931f4db0`, 6,342,218 bytes (`20261228T164902240Z-25512-sbofiq`).

The six-file source plan SHA-256 is `32868f892bd534feb137c4bb0128772519afa1bfd7ca222b4343c4328158f1c6`; patch SHA-256 `3b5d56a701a99107ec2ad1772a76f8bc4928eda55eb70e345f9739f32aebaa5d`. Guarded installer `ifc-description-v4-install.py --plan earlier-tag-name` verified all pins and exact pre/postimages without application (`20261228T164925141Z-26041-11h03i`). Browser verification, staging, and applying source belong to the release owner. No production source or Pages changes were made.
