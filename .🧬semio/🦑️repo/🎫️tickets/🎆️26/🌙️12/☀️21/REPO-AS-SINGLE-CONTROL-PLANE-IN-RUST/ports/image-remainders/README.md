# image-remainders (report patch, gc half)

Independent. Deletes nothing; no second reading needed for deletion. `sh apply.sh` checks, `sh apply.sh --apply` applies.

- `repo cache gc` names every declared image directory and birth that holds a receipt and no image, or an image and no
  receipt, with its size, in both languages, and says the next exclusive opening finishes it;
- the compiler image reclaim answers "absent" for such a remainder instead of failing.

Not in it: `repo doctor`. Its probe is Rust (`🩺️doctor/🔎️probes/🦀️.rs`, `missing_graph_images` looks only for
`image.json`), which may not be compiled before "install done".

Checks (tree copy): remainder law 8/8 (oracle: Python `st_blocks`); cache gc 34/34; dedupe 12/12; names clean.
