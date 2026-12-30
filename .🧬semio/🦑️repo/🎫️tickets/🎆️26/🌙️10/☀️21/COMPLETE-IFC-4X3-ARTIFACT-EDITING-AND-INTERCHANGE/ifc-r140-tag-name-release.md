# R140 IFC4 and IFC2X3 occurrence Tag

The standalone editor exposes Tag in English and Kennzeichen in German when the selected simple element inherits the exact optional IfcElement.Tag declaration. Set, clear, Undo, Redo and draft replay use the same edition owner as Name, Description and Object type. The IFC4 project had no Tag control. Worker tests also checked IFC4 proxy and type-product exclusions, complex occurrences in both editions, stale revisions, source retention and mixed commands. The schema and field-domain references are in [the Tag feasibility report](./ifc-earlier-tag-feasibility.md).

The IFC2X3 Name owner now admits an escaped STEP payload up to 32,767 bytes. IFC4 retains its declared 255-scalar Name limit. Both reject malformed surrogate input. The R139 worker accepted two IFC2X3 requests beyond the STEP ceiling in `20261228T164709944Z-22010-vvhuud`. The current ordinary source passed all nine Name cases in `20261228T165355421Z-33550-zez9qp` and all four Tag cases with 42 assertions in `20261228T165418812Z-34271-es8822`. WebIFC 0.0.81 independently decoded the exact boundary values for both editions in `20261228T164802330Z-23601-9q5e26`.

The exact browser candidate exported three IFC4 and four IFC2X3 states. The IFC4 set, clear and Undo used a Tag with apostrophes. The IFC2X3 states included a German Tag, a refused 32,768-byte escaped Name, an accepted 32,767-byte escaped Name and Undo. Seven real downloads matched intended bytes, with WebIFC comparing all 52 or 17 records as applicable. Capture inventory `20261228T165317819Z-32526-blcajt`. The German refusal identified an invalid or too-long Name. It did not display the byte count.

After the installed checkout reopened in a real browser, an IFC2X3 draft with Tag `Bauteil Ä-17` and Name `Treppenwand` was saved and restored through the document and revision chooser after a page reload. The restored export and two sequential Undo exports matched the expected original bytes and field changes. WebIFC compared all 17 records independently for each result in `20261228T165601179Z-37508-6oin35`.

## Release receipts

- Shared source installation `20261228T165349091Z-33346-4k93ng`, strict TypeScript `20261228T165355365Z-33552-5daens`, ordinary build `20261228T165355394Z-33549-zec893` and exact candidate comparison `20261228T165409914Z-34028-51xiwr`.
- Guarded Pages installation `20261228T165423404Z-34439-r6vvb5`. Independent installed verification `20261228T165430360Z-34714-vnqkw7` matched all eight payloads and 6,342,218 bytes, manifest `a7fad282f8c57b72548f59037770f8b8de88f758f0f4dc5056353a2f931f4db0`. R139 was byte-verified before replacement in `20261228T165409913Z-34030-upmgd7`.
- Validated public HTTPS at 16:56 UTC returned HTTP 404 for the default project URL and `ERR_TLS_CERT_ALTNAME_INVALID` for the custom domain in `20261228T165617090Z-38079-18uyr1`. The local checkout is ready for its owner to commit and push.
