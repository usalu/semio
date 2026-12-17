# Darwin Rust Compiler Substrate Binding

The managed Rust compiler now validates the Darwin substrate through the live canonical partition before entering the writer. The schema gives the substrate a single purpose, Rust partition identity, directory backend, sensitive case requirement, and MiB reservation unit. The compiler reconciles the privately issued image with the authored Rust partition directory and the original lease namespace. The canonical mount root, anchor path, filesystem bytes, and exact maximum physical reservation must agree with the accepted declaration. The Native image capability still supplies the opening identity and original control binding.

The existing case probe and compiler opener remain the sources of case evidence and native custody. The new boundary does not accept a replacement directory or lease namespace supplied by a caller. The portable tests exercise a coherent but wrong graph partition and a coherent foreign lease namespace, so a valid-looking receipt for a different role cannot satisfy the compiler contract. The fixture also covers native owner refusal, foreign mounts and anchors, fold-safe mode, undersized observations, and a misaligned declaration. The existing Windows path continues to use its directory case proof.

| Verification | Repo run | Outcome |
| --- | --- | --- |
| Directory provisioner and Native reservation inventory | `20261217T012459741Z-75401-ndm51v` | Existing owner issues a directory image and carries no persistent APFS placement operation |
| Authored compiler admission before the new binding | `20261217T012654132Z-77736-4k88ep` | Expected failure, with the Darwin binding absent |
| Live authored compiler parse | `20261217T012815687Z-79216-7ulnij` | Parsed with the concurrent cleanup preserved |
| Final authored compiler and substrate tests with independent SQLite oracles | `20261217T013014236Z-80793-mvu9ww` | Two tests passed, with 124 assertions |
| Authored compiler and substrate module load | `20261217T013035692Z-81373-943l6r` | Both modules loaded through Repo without opening a compiler partition |

The existing subset schema validator does not enforce `multipleOf`. The boundary enforces the declared allocation unit directly and verifies the reservation difference from the same unit. The SQLite admission oracle independently checks these geometry constraints.

Fresh macOS placement still needs an original-bound platform issuer for the persistent case-sensitive filesystem, a receipt tying it to the canonical Rust directory, and cancellation recovery that retains or removes only the operation's own backing. The existing allocator and platform options were left unchanged. This slice authorized binding checks on the compiler's existing partition and performed no mount, provisioning, or build.
