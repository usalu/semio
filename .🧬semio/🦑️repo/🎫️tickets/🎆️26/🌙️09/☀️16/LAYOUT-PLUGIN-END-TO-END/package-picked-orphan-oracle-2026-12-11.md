# Picked Original Package Oracle

The picked-image Package acceptance oracle checked the selected original bytes but allowed unrelated asset members that no resolved manifest link referenced. The current oracle now rejects those unreferenced assets while allowing a second legitimate manifest-referenced original. This changes ticket acceptance only, not product output.

A Python zipfile-generated orphan fixture reproduced the false green in 20261210T231751874Z-77078-mujy4u. After the fix, all seven linked-source, seven missing-source and six picked-image fixtures passed with fflate in 20261210T231826118Z-77764-bcc7e3. Python zipfile independently checked the orphan and second-reference rosters in 20261210T231826118Z-77765-ppwg1l. Generated ZIPs were removed. The actual signed browser journey remains unexecuted.
