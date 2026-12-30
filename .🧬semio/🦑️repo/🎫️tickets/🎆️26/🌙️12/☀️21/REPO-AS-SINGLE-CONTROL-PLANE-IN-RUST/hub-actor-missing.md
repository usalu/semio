# 🪪️ The missing `🪪️hub-actor` folder

Read on 23 December, 19:45, only from the local state of this Mac (`.cache/f/state.ckp`, written 23 December 11:54, and `.cache/f/sets/ledger.jsonl`). Nothing was fetched, written or started. The network drive with the store was not opened.

## Answer

- **The events arrived here.** All four files are known as the current shared version, and all four stand in the queue "to be fetched and applied". They were neither held for a question, refused, nor deleted.
- **They were never applied**, because sync has been off since. Apart from this state file nothing of them is on this Mac: a search by hash in the cache and by size and hash in the renderer, the December tickets, `lost`, `partial` and `quarantine` found no copy.
- **Whether the content is in the store is open.** The queue proves the event, not the content. Answering it needs one look at the network drive (see below).

| Path below `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🪪️hub-actor/` | Machine | Published | Bytes | SHA-256 |
|---|---|---|---|---|
| `🟦️.ts` | g1-m14 | 23 Dec 07:35:25 | 5404 | `5bf1c8e42e4ba3fde7ccb5765713ddfca74a4f9e5c24b604a7a34114ff7bc502` |
| `🧪️tests/🟦️.test.ts` | g1-m14 | 23 Dec 07:35:26 | 4227 | `593add8441cb60cace8ee5173f7564060a1ffbb6b45b62e0462d19a450978cb3` |
| `🧪️tests/🧫️fixtures/🔣️.json` | g1-m14 | 23 Dec 07:35:27 | 2463 | `5461a95ce7a295eb26359686dbb5ab70df3a32c9443531f313302fa6c5f69b7e` |
| `🧪️tests/🧫️fixtures/🔣️.schema.json` | g1-m22 | 22 Dec 17:08:09 | 1380 | `6dff9fcff9bb7f962ca577db232ed6455ed69481962762d1226701e73c187d4a` |

## The three files that import it

| Path below `…/🏛️ShellHost/` | On this Mac (g1-m14, 22 Dec) | Newer version waiting |
|---|---|---|
| `🗄️shell-uri-documents/🔸️open-document/🟦️.ts` | 05:56:48, `11abe264…` | **yes**: g1-m14, 23 Dec 07:35:12, 17788 bytes, `dd2a8aae6942a652fd232ffdd300fd3139e750aada4b7944fcc425937205a60a` |
| `🛫️spawned-session/👁️switch-spawned-role/🟦️.ts` | 05:56:48, `6fa21a0a…` | no |
| `🛫️spawned-session/🟠️switch-plugin-app/🟦️.ts` | 05:56:49, `dac76a90…` | no |

The version of `open-document` that waits was published 13 seconds before `hub-actor/🟦️.ts` by the same machine. Whoever takes over the folder should take this version too, or compare both.

## How it came to this

The three files arrived in one change set of 7 files (`1797915394596-000000-g1-m14`), and that set was applied whole. The hub-actor files were not part of it, and in the state saved before this one (11:51) their paths do not exist at all. So the set was already incomplete when g1-m14 sent it: three files that import a new folder went out about 26 hours before the folder's main file.

- **Likely, not proven:** g1-m14 held the new files back, or did not see them yet, and sent the changed ones alone.
- **For the scenarios:** receiving whole sets is not enough. A sender must not send a file whose new import it holds back or has not published. The rule for modules exists in the repair series (a file waits for the module it imports); whether it covers exactly this case, a relative import of a new folder, is being checked.

## Drafts with the same name

g1-m22 published four files on 22 December, 16:27:58 to 16:27:59, below `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-FLOW-PLUGIN-WORKING-END-TO-END/hub-actor-draft/`. They are waiting here as well.

| File | Bytes | SHA-256 |
|---|---|---|
| `module.ts` | 3728 | `898a59b6177c19b06791fe5d126e565a4f621293f32fa5523ad98bdf3cd2115f` |
| `hub-actor.test.ts` | 5043 | `ecf9fe984781e7093eaa96e6ae69dce04ea30f089e3a420451a3e411db499f8c` |
| `fixture.json` | 2366 | `f29459d97bd13ba92644d3cfb2ddd94c959259fe954f9f186a5d454dca0eb873` |
| `fixture.schema.json` | 1380 | `6dff9fcff9bb7f962ca577db232ed6455ed69481962762d1226701e73c187d4a` (same as the published schema) |

## What is still open

To say whether the content is in the store, someone has to look for these hashes on the network drive, read only. My task forbids touching that drive, so I have not done it.
