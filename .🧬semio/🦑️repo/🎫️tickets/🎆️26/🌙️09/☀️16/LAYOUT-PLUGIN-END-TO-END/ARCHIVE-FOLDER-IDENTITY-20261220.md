# Archive Folder Identity Recovery

The missing `into_folder_parts` was part of an authored folder identity migration. Restored authenticated g1-m02 ingress (`3dd1f0e4d35ff71470c0da9879856e9b27852cd74a68ce41d23bf6d526dbfe4f`), paged parent (`73699174276b26a6666ffa75076eee7dd5d3f47ff8775032ea8decbf04138ad5`), reactor intake (`6d7bc353f86f4c51cd193c23930e3548d1991bd5a2d890839bdd5ade818491ec`) and runtime caller (`843df71eb6e23fb2d9c222c7561ffabe3128c88301132886d58caa195422a4ff`). The actual Begin document and app witness are checked throughout intake and bound with a paid effect before publication; pages and identity move together into the paged parent.

A neutral identity fixture and Rust identity/witness regression were added. An independent SQLite oracle passed all three fixture rows. The Rust regression has not been compiled. Strict source limits report zero over and document-media test near at 3692/4000 active lines. No heavy build was run.
