# Hub source capability recovery

The planning failure `20261227T092346671Z-34810-kqcfhz` named `🔌️plugin/📇️registry/🌎️hub-source/👷️capability/🔣️.json`. A bounded scan of production TypeScript plain relative imports in the live Hub-source subtree (`20261227T093553336Z-62648-ghkctz`) found this was the only missing target.

Authenticated peers g1-m10 and g1-m22 returned identical 456-byte JSON, SHA-256 `6ed6270fd60617a6f1f48159cf63448270bce07ce307eabd62601e16931d6178` (runs `20261227T093603981Z-63211-43mu97`, `20261227T093603982Z-63210-g0x7bs`); g1-m11 reported missing. Both complete payloads, lengths, paths and hashes were verified, JSON parsed, and exclusive creation succeeded `20261227T093627982Z-64159-eu94p9`. Direct capability module import passes `20261227T093634913Z-64389-ee9lgn`. The scan does not claim coverage of nonliteral imports or other subtrees. No build was started.
