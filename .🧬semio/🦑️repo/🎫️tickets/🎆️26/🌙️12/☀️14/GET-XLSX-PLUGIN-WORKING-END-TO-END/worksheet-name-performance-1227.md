# Worksheet navigator name suggestions

The Add Worksheet control finds its first unused localized name by scanning the existing names once, collecting matching numeric suffixes, and checking successive numbers against that set. English and German prefixes still start at the worksheet count plus one and use the existing Unicode lowercase comparison. Leading zeroes and plus signs do not occupy a canonical name.

The live Rust function, compiled in isolation with optimization, matched eight fixture cases. The native probe reported 18.280 ms before and 0.052 ms after for 1,024 consecutive collisions, and 299.904 ms before and 0.194 ms after for 4,096. These are isolated samples of name generation, excluding workbook parsing and navigator rendering. The independent openpyxl oracle matched all ten fixture entries and accepted the suggested names when creating real worksheets. The integrated worksheet-pin Rust fixture and mounted navigator still need execution.

The benchmark probe is [worksheet-name-native.py](./worksheet-name-native.py). The verified runs ended at 09:00:49 and 09:01:16 UTC. The audited keyboard shortcut remains a separate retained command task. [Worksheet shortcut and locale](./worksheet-shortcut-locale.md)

The repository Rust law was submitted as run 20261227T090202413Z-81485-thkwpb. It received 256 MB and was waiting to grow its tooling reservation to 2,048 MB during promotion.
