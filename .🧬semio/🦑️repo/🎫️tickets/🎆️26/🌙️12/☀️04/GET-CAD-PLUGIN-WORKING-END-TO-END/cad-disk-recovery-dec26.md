# CAD disk recovery candidates

Start with the retired native diagnostic unit `~/.sbct/ct/b/debug/build/semio-s-artifact-cad-cad-editor/9740e0603cd0b9d3`. Its `out/cad_editor_import_progress-9740e0603cd0b9d3` is a generated arm64 Mach-O executable dated 12:10 local. It has 3,746,040 allocated 512-byte blocks, about 1.786 GiB, and one filesystem link. No browser, Vite or compiler process was observed holding this unit. Removing the obsolete complete unit keeps its inexpensive fingerprint and output lifetimes together. After release, use the `df -k` available-block delta to decide whether any further action is necessary.

The source audit samples showed 12,443,328 KiB available at the last checkpoint. The 13.5 GiB hard mark corresponds to 14,155,776 KiB, so the remaining deficit was 1,712,448 KiB, about 1.63 GiB. Free space was changing while the host's automatic and requested cleanup ran. APFS can share file extents across separate inodes with a link count of one. No snapshots were listed for `/System/Volumes/Data`. The occupied blocks shown here are charges and cannot certify a free-space gain. The fresh, linked test executable is the best first candidate because it avoids removing source or warm browser dependencies and is less likely to be a named-core reflink.

If the host still needs more space, the remaining stale native `~/.sbct/ct/b/debug/build` partition charges 12,924,748 KiB including that first unit. The historical `production/compile-tests.md` documents it as a cross-source native cache that reused stale units. Its successor `~/.sbct/ct/b191` charges 19,000,628 KiB and should be retained. No writer appeared under the older partition in the open-file sample. Use the actual free-space delta after the first removal. Four additional inactive generated outputs in the old partition hold approximately 1.10 GiB of charged blocks combined:

| Complete unit under `~/.sbct/ct/b/debug/build` | Largest observed output bytes |
| --- | ---: |
| `semio-s-artifact-cad-cad-editor-fixture-dispatch/41b1065aab48cf31` | 369,087,704 |
| `semio-plugin-actor-input-decoder/508a27da66648099` | 298,444,936 |
| `semio-plugin-actor-input-wire/6ea0cf63093c7966` | 290,209,896 |
| `semio-s-artifact-stdio-txt-tests/71e8aea321d7262b` | 226,308,800 |

The large old `~/.sbc/named` and `~/.sbc/i/cad` directories charge 2,496,884 KiB and 1,445,892 KiB respectively, but their pairs of roughly 739 MB cores can share APFS extents. They also carry diagnostic provenance. The native scratch executable is preferable as the first cleanup. `~/.sbc/nraw-dec26` contains a charged 338,981,155-byte core with the same length and recorded provenance as the retained `i/v192r` stripped core, so removing that tree cannot be relied on to reclaim the core’s charged space. Its Vite output also remains useful for existing native package rehearsals.

Keep `~/.sbc/w-v192r`, `~/.sbc/i/v192r`, `~/.sbc/site-v192r`, and `~/.sbc/{s,b,t,cargo,tools}`. Preserve the prior packed comparator `~/.sbc/site-v192p` and the separate native test partition `~/.sbct/ct/b191`. The active Vite wrapper's working directory was inside `w-v192r`, and its command named that tree’s dedicated browser instance inputs. No files were removed by this audit.
