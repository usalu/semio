# Defects found by the audit in existing extension operators (22 Dec 2026)

- **list**: `list.get` reads an input `count` that is not declared as a channel; negative indices silently become 0; `list.range` has no upper bound; `list.remove` silently ignores a missing index; `list.set` allows gaps.
- **bim**: `list_from_variadic` and `collect_elements_and_spaces` sort keys as text, so item 10 comes before item 2.
- **brep**: `brep.io.exportDwg` / `importDwg` call `export_mesh` / `import_mesh`, so the format is probably not DWG.
- **math**: `math.sqrt` of a negative number gives NaN without an error.
- **primitive**: `core.boolean` and `core.image` silently use false / empty on a bad value.
- **draw**: a point without `x` or `y` silently becomes 0.
- **dictionary**: `dictionary.keys` joins keys with commas in one text, ambiguous when a key contains one.
- No tests existed for 18 of 19 draw operators and about half of the list and dictionary operators.
