# Threaded comment preview custody

OOXML permits a threaded comment to omit its text element. Its stable comment and parent identities still establish where a text-bearing reply belongs. The viewer now keeps valid, textless roots in worksheet ownership and still omits empty captions. It rejects duplicate roots at the same cell even when one has no text. Replies are indexed once by parent and preserve their package order and anchor checks. Existing 256-record and four-caption limits remain in use.

- The language-neutral fixture covers an absent body, an empty body, a whitespace-only body, an absent reply body, reply-before-head ordering and duplicate-head ambiguity.
- The independent jsonschema, lxml and openpyxl reference passed all three fixture cases in 20261229T185337241Z-32908-bsw94o.
- The extracted Rust projection reproduced the failure on the sealed source and passed all three cases on the current source with modeled XML ports in 20261229T185617564Z-53167-8d5t91.
- Source e2013b9e5ea384dddd2dddf92fb3232a280a050e48cc51d1e2233d99745ebad5 parsed and resolved its fixture include in 20261229T185507959Z-44785-0z7j5s. The actual Rust viewer suite remains pending. The 40ef browser release started before this edit.

[Microsoft MS-XLSX threaded comment type](https://learn.microsoft.com/en-us/openspecs/office_standards/ms-xlsx/42f9b03d-9662-4204-9783-dbeb324a691c)

The receipt-pinned rich viewer journey now checks the exact A2 reply caption in English and German after workbook import. The independent ZIP, openpyxl and lxml fixture checker passed a round trip and twelve corruption specimens, including a severed reply from a textless head, in 20261229T190136334Z-13803-qy3gu9. Journey step enumeration passed in 20261229T190136334Z-13804-5oynju. Real browser execution remains pending.
