# Named and occupancy quote reproduction

The full pjq-derived stage is archived as `🗑️generated/named-occupancy-quote/stage.tar`, SHA-256 `7bb7e86175b0610b4c97d71ecd94e579feaf6246f7850ae5af17ca4291c3d897`. The input manifest and the reproducible archive and verification scripts are beside it. Archive verification passed: 94 unique members, all candidate hashes and the staged deletion checked. The archive includes the registered `numeric_packet_quote` test with a formula array and explicit quoted/fallback turn counters.

The repository stage runner accepts a directory, not a tar archive. Extracting the full stage under this ticket would create ingress paths of 257 and 266 characters, exceeding the user's 256-character path limit. A repo-managed short overlay is therefore required for execution. The released origin overlay `/Users/ueli/.lv/o/3f08/st-agent-fe948b` is preserved; 16 of the 28 quote-file preimages differ from pjq, so it must not be used as if it were the same snapshot or overwritten. A fresh exclusive short clone or a freshly prepared pjq managed overlay must be validated and the archive applied there without touching the preserved origin.

Once a valid short stage directory is available, the exact managed stage invocation is:

`repo stage cargo <short-stage-dir> --store=shared --configuration=prototype -- test --locked --manifest-path ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/Cargo.toml --package semio-s-artifact-stdio-xlsx-base-packet --test numeric_packet_quote -- --test-threads=1 --nocapture`

For an independently verified, exclusively owned short source overlay, the corresponding supported direct Cargo ingress is:

`repo cargo --store=shared --configuration=prototype --capture=<ticket-capture.json> -- test --manifest-path <short-overlay>/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/Cargo.toml --locked --package semio-s-artifact-stdio-xlsx-base-packet --test numeric_packet_quote -- --test-threads=1 --nocapture`

No Cargo test was started. At the latest repo capacity sample, disk was at hard pressure: 12.88 GB free against a 14.50 GB hard threshold, with repo-owned GC active. No native verdict or measured fallback reduction is claimed.


## Native compile and corrected stage

The managed locked test run `20261212T174621299Z-32626-1kfh3w` reached Cargo (`20261212T174906442Z-34722-akyda3`) and failed with a mismatched delimiter in `array_item_stream.rs`; no fixture ran. Its native receipt and output are preserved under generated/named-occupancy-quote. A full syntax parse found the same defect in `consumer.rs`. Isolated corrections have SHA-256 `29e83559f79bd1b51f215f0ed5d81ee6ed5984938abcfdd4d0da36e798a49e05` and `9832fbd836004858ddc905ecf68463bf1cdc85ceab0db645ecb923cd7cd17305`. All candidate Rust files then passed rustfmt parsing (run `20261212T175132029Z-37740-6bok0y`). The corrected 94-member archive `stage-syntax.tar` has SHA-256 `1e5928c76743c0952ccbb639d186654ce8d18db0be7581f96dfc8dc605928740`; archive verification passed and a fresh exclusive short stage was created at `/Users/ueli/.lv/o/3f08/nq-1e5928`. A managed retry was started; its result must be recorded separately.

The corrected managed retry `20261212T175209887Z-38375-6knwh0` was refused before compilation: underlying repo cargo exit 75, 4.2 GiB free against its 8 GiB gate. No corrected native fixture verdict exists. Its receipt and output are preserved in generated/named-occupancy-quote. The first, terminal overlay `st-agent-49e7d3` was exclusively locked and retired after checking no readers or mounts and verifying its archive; the measured free space rose from 4,390,100,992 to 5,469,958,144 bytes. The retry overlay and the independently verified origin overlay were left intact.
