# Managed JPEG Work and Failure Receipts

The guarded candidate `wgpu-mounted-canvas-raster-jpeg-receipts-dec13.zip` has SHA-256 `d5beca436e5c683eadaf3e6ed6943786becf9e319aea57d8acdb97a5c4d924a3`. Its journal replay at snapshot `1797191163409-000000-g1-m17` verified 237 source guards and eight supplemental files after applying 284 later events. The replay preserved all 24 divergent files on the retired worker. The live replica was left untouched.

## Decode and retirement

Managed JPEG dispatch uses typed Work quotes. The entropy block quote is capped at 1,024 source bytes and the restart and terminal phases quote two and one byte respectively. Unfunded turns preserve progress and perform no charged work. The original batched JPEG entry point retains its batch behavior. On a nonallocation turn, a decoder error carries the measured copy effect, prepaid Work and original effect marker. An accounting mismatch remains unreconciled. A reconciled error retains ownership long enough to retire the decoder and return its memory credit.

The decoder-focused checks covered actual blocks in a 262 KiB fixture and compared output pixels against Sharp. The current composed image decode runner passed seven cases, including exact PNG pixels, exact JPEG pixels, underfunding and malformed JPEG with paid retirement. Repo run `20261213T194806461Z-344-26gxyu` records the results. See [the decoder receipt tests](jpeg-peer-receipts-dec13.md).

The private frame runner passed seven cases with JPEG admission enabled in generated test source. It matched Sharp pixels at private prepared input, verified that malformed PNG and JPEG do not publish, and tested cancellation between decoder retirement and workspace credit release. Repo run `20261213T194806447Z-345-ru0sl5` records the results. The test uses the conversion’s `step` entry point and a prepared-input stand-in.

## Mounted renderer validation

Staged managed admission remains PNG-only. The mounted route currently turns a reconciled content failure into a frame failure, and a draw for an omitted raster can fail or reuse a stale texture. Product admission needs per-raster suppression tied to both draw emission and retention, while surfacing accounting failures. It also needs a verified way to fund the largest indivisible decoder turn when the frame passes through its ordinary scheduler. The private fixture and its temporary gate do not exercise mounted WGPU or the production `step_preallocated` path. The local Rust image reported zero free bytes, remote admission returned Unauthorized, and the checked peer was in backoff. A source-matched runtime build and GPU verification remain pending.

## Metadata overlay and current candidate

The successor `wgpu-mounted-canvas-raster-jpeg-metadata-dec13.zip` has SHA-256 `f7c93de121f4155e1d5a3ad568b8959fac9a96c80445cdd7f0ec8f6679dd41f0`. A fresh guard replay at snapshot `1797191318621-000000-g1-m12` applied 426 later events from 19 origins, verified all 237 sources and eight supplemental files, and preserved 24 local divergences.

JPEG APP and COM metadata now quote at most ten Work units for the bytes inspected. A large skipped payload advances source progress across its full validated extent. Thirteen decoder tests passed, including four 65,537-byte skips, underfunding, malformed metadata, referenced pixels and paid retirement. Both seven-case integration suites passed against the successor. Runs `20261213T195239709Z-4319-6vywgx` and `20261213T195239695Z-4318-s82sgr` contain the results. See [the metadata overlay tests](jpeg-peer-marker-dec13.md).

The mounted regression fixture specifies two generations. It uses Sharp output for a valid JPEG and then replaces its stable asset key with malformed JPEG or PNG alongside a valid independent raster. It checks all repeated and overlay references, old texture retirement, cancellation and ownership failure. The [fixture](mounted-raster-malformed-replacement-dec13.json) records expected outcomes and still needs the mounted test runner and implementation.
