# BIM wall product, material usage and attachment proof at 15:27 UTC

The exact private source stage `zic-house-bcf-first-wall-material` has inventory SHA-256 `c254dcc19f2a4091ef37f2e9b59e6bd7fcd3f6f5bab57e81734f86c835bed177`. Guarded inspection checked 117 paths and two guarded modules. The source audit parsed 102 Rust files and found zero unconditional method collisions. Runs `20261212T152653098Z-50527-8f1sns`, `20261212T152711177Z-50745-g622xc` and `20261212T152711204Z-50746-6fueas`.

## Same-writer first wall

- The retained writer now has a staged `IFCWALL` occurrence path. It reads the authored key and name, builds the stable GUID incrementally, revalidates the actual typed shape and placement, and commits the occurrence after its definition. The source fixture expects #503, exercises denial and a foreign job, replays the committed row, and closes product custody before its shape. [Product and carrier evidence](ifc-first-wall-product-carrier-report.md)
- The material usage path resolves the wall occurrence's actual type key in the issued ordered library. It validates the original type receipt, the layer set and the current product. The carrier supplies the actual issued shape's left offset. The lower writer incrementally writes `IFCMATERIALLAYERSETUSAGE`, validates the canonical signed offset and exact predecessor before append, and seals the typed receipt. The source fixture expects #504, checks denial, same-writer replay and separate receipt verification, and retires the material owner before the product. [Material source review](zia-zib-wall-material-review.md)
- The attachment proof now supplies the exact typed authored values for existing IFC rows #505–512 from the original mesh grid and storey. The eight property rows, property set and relation still need paid IFC publication. The first property will use the actual #504 receipt and the final one will permit the next wall only after the actual relation receipt. The new swept and curved point continuation work remains behind that order. [Attachment proof](ifc-house-first-wall-attachment-proof.md), [Curved point handoff](ifc-house-curved-point-handoff.md)

## Independent verification

IfcOpenShell checked both historical captures for the eight ordered attachment fields and their IFC value types on each welded wall, and the original property set and relation GUIDs. It refused a different IFC value type, target, property order, relationship GUID and material reference-line offset. Runs `20261212T152653089Z-50528-c17m4n` and `20261212T152711189Z-50744-7fqeny`. [Portable first-wall fixture](ifc-house-first-wall-vectors.json), [Portable west-wall fixture](ifc-house-west-wall-vectors.json)

These staged Rust fixtures have not compiled or run. The production IFC route still requires full cold original-carrier ownership, graph delivery and retirement. Fresh native, hosted/WASM, Stdio and same-cut BCF/IFC acceptance remain pending. [Production mount seam](cold-ifc-mounted-carrier-entry.md)

The local host reported 6.42 GB free against a 14.50 GB admission floor and its authoritative origin remains retired. The sampled fleet reported zero ready workers, one working, five silent, twelve offline and one absent. Both pinned previous build cuts were present and their supervisor remained live. No shared source publication or peer data change occurred.
