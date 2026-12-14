# Retained Worker Source Audit

The observed a271a7ee86ca46c71dde34737c8066b69fb40d587ce616f28fd34697dfd6ad24 generation is the runtime worker, not the door. The current door observed was f4bc624ae687468d6f41e030513d10efe4f2c71233bf4912b30b82daa48624a3.

The current door and all nine observed current worker snapshots were SHA-256 verified. Every snapshot contains native-build/🟦️.ts with SHA-256 c0e78c4454c2b58cd2bfb4220b6f890eed2b2c7dac69114cb277890b1fd35e49 importing rustSourceFileCeilingV1, and native-build/📥️source/🟦️.ts with SHA-256 52d904f7b6e4a627ea387cb22ef560bc9a3f1d706dc37a5e92d77e5beee93800, which has no such symbol. Both member bytes matched their recorded hashes.

These individually read current pointers are not proof of an immutable partition group. They do establish that this pointer set cannot repair the observed named-export failure. No graph work, pointer mutation, promotion, pin manipulation or processes were started.
