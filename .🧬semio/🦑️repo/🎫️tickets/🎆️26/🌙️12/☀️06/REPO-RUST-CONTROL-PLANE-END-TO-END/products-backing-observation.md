# Products backing observation

## Live evidence

The installed `repo doctor --only=storage --language=en --json` returned exit 1 and one `storage.published-backing-missing` error for `products`. Its facts report `loaderBlocked: false`, and the dry-run of safe repairs offered no action.

The Products policy points at `.cache/b/p`. A bounded, read-only metadata and receipt observation during Repo run `20261220T011029280Z-81646-lbxade` found these entries.

| Entry | Device | File index | Byte length |
| --- | ---: | ---: | ---: |
| `.cache/b/p` | 16777234 | 496957727 | |
| `.cache/b/p/fixed.dmg` | 16777234 | 496958024 | 25768796160 |
| `.cache/b/p/m` | 16777247 | 2 | |
| `.cache/b/p/image.json` | 16777234 | 496958516 | 318 |

The published receipt specifies the same backing device, file index and byte length. The data root is a directory on another volume with Products entries. There is no `fixed.dir` anchor. The mounted image backing is already present at its declared path. The observation establishes the backing identity only. Mounted reader and kernel device custody have their own admission checks.

## Source correction

The Rust storage report originally interpreted a receipt with no directory anchor as missing backing. Its loader guard already accounted for the mounted image filename. The Facts schema now distinguishes `image-backed`, `published-backing-missing` and `published-backing-unverified`. The classifier observes the receipt through the anchored workspace with a 4 KiB read bound while retaining the image file descriptor. It compares receipt version, device, file index and byte length. The report reserves the missing finding for an absent backing and reports an unverified image separately if the observed entry cannot be matched. Pending publication retains precedence.

The fix concerns observation and reporting. No live image, receipt or mounted root was modified, restored, detached, or retired.

## Verification

The shared named fixtures and independent Node filesystem oracle passed 17 physical layouts, seven volume cases and four schema refusals with strict Ajv validation in `20261220T011414967Z-88761-2alyha`. The image rows cover an exact receipt, a malformed identity, changed file identity, changed byte length and the wrong entry type. The Rust probe also consumes these shared cases. The installed binary still reports its earlier behavior. No local release build or install was attempted at the soft disk floor.

The retained Rust probe used the pinned nightly and matching compiler sidecars with a 512 MB Repo capacity grant. Run `20261220T011702087Z-92485-umk3wi` compiled the current code through the link step, where the pinned linker rejected the MacOS 27.3 SDK TAPI files. The already installed MacOS 26.5 SDK linked successfully. The final run `20261220T011923183Z-94783-opoq9u` passed all 16 selected tests. That includes the shared filesystem cases, the rule catalogue, bilingual rendering, and an exact check of the live Products directory that returned `image-backed`. The standalone test filters out the unrelated unknown-partition gate because that gate belongs to the full CLI. The probe deletes its temporary build products when it exits.

The independent oracle rerun after its fixture portability adjustment passed in `20261220T011753653Z-93466-5r9254`. The local fleet blocker `g1-m03-232` records the installed finding pending release integration.
