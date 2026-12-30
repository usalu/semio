# Literal glTF companion paths and Meshopt payloads

## Literal selected names

The former glTF resolver applied URI decoding to both authored references and picked filesystem names. A legitimate percent sign in a filename could trigger a malformed or changed decoded path. The current browser and Rust implementations decode the URI only, validate the resulting resource path, and compare it to the literal selected name. The neutral fixture contains a glTF document with a percent sign and BIN and PNG resources with reserved punctuation, including a literal percent escape. The same fixture rejects literal query or fragment syntax and decoded traversal.

- The focused browser regression reproduced refusal of `example 10%/model 100%.gltf` at `20261230T005925936Z-2049-wc4ca2`. The current browser path packs exactly the same bytes as the equivalent ordinary-name fixture, and tests still refuse unsafe paths. The current imported file decoder, drop router and document-load tests passed 113 cases in `20261230T010625271Z-26011-6x5u4u`.
- The isolated live Rust path module compiled and passed the shared fixture and path refusals, with Python urllib as the independent URI decoding reference, in `20261230T010336810Z-16117-ydu13g`. The full codec test that compares GLB encodings is authored and remains unrun.
- The Chrome/glTF-Transform oracle decoded exact texture pixels and UVs from the current converter with the reserved-name fixture in `20261230T010133183Z-9338-aa5ewp`. The freshly mounted positive release check is still pending.

## Meshopt compressed geometry

The previous browser packer moved the ordinary buffer view but left the compressed view at its old buffer index. Required extension input with a URI-less fallback buffer failed outright. Current packing relocates both views into the binary buffer and preserves the documented placeholder when needed. It validates both spans and applies an aggregate decoded-size budget before preview. The fixture independently encodes and decodes the geometry with meshoptimizer; the strict Pages smoke checks exact decoded positions from the actual chooser import. See [Khronos EXT_meshopt_compression](https://github.com/KhronosGroup/glTF/blob/main/extensions/2.0/Vendor/EXT_meshopt_compression/README.md).

- Both former failures were reproduced in `20261230T010534695Z-23172-vc4l0n`. The focused importer suite passed 41 cases, including malformed compressed spans, attempts to source from an absent fallback buffer and decoded extent overflow, in `20261230T010723004Z-29568-lqi7u9`. The owner TypeScript check passed in `20261230T010646671Z-27538-ccbgdf`.
- The strict smoke fixture's glTF-Transform oracle independently recovered the exact compressed triangle from the current converter in `20261230T010803849Z-31951-4bourj`.
