# Missing paid JSON grammar receiver donor search

The live source `🧰️framework/🔨️modules/🎒️pack/🔤️json/🦀️.rs:13` declares `📥️decode/🫳️borrowed/🎟️paid-window/🧳️receiver/🦀️.rs` and publicly re-exports `JsonPaidGrammarReceiver` and `JsonPaidReceiveStep`. That receiver file is absent. The sibling paid-window token and number modules are present, as is the borrowed grammar and its bounded paid read window infrastructure.

A recursive path-name search of the local `.cache` found no retained receiver directory; this does not exclude unnamed content-addressed blobs. Read-only `git log --all --oneline -- <exact receiver path>` returned no commit. An authorized `repo fleet mesh call g1-m22 read` of the exact path returned `missing`. No donor, digest, or exact exported implementation was established by these checks. Do not copy a guessed unrelated receiver or remove the public declaration as a substitute for restoring its contract.
