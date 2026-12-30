# Retained content package

The preview run 20261227T042716709Z-91661-8t3nhl stopped before tests because the retained tree facade and workspace already declared `semio-ui-retained-tree-content`, but the package directory had not arrived. The existing canvas and paint implementations and their neutral fixtures remain in their original sibling directories. The missing crate root and Cargo manifest now declare those exact modules by path and their actual scene, contract, serde and JSON dependencies. No existing source was moved or copied. All module, workspace and dependency paths were checked on the live tree.

The exact six preview cases were submitted again as 20261227T043030693Z-99465-0wcy9r; compiler and test results are pending. Existing canvas and paint Rust fixture tests travel with the original modules.
