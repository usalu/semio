# Mesh notice Unicode boundary

Mesh gate success, refusal, and error previews now honor their existing UTF-16 limits without splitting surrogate pairs; pre-existing isolated surrogates in preview text become replacement characters. The success result itself remains unchanged. Refusal command log previews use the same boundary rule.

Focused Bun tests passed 3 tests and 13 assertions. The neutral fixture includes emoji at the 40, 160, and 200 unit boundaries. Python independently computes bounded UTF-16 previews and strictly encodes parsed JSON notices; the refusal case exercises the gate, and the success case exercises the actual notice formatter with an unchanged result. No service was deployed or restarted.
