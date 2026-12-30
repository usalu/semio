# Pane mutation registration audit

At 14:39 the newly added SetWorksheetPane had these concrete gaps: the mutations Cargo manifest used an invalid relative path to the worksheet-cells crate; its correct sibling-schema path is ../../../🔺️diff/🪡️worksheet-cells/📦️packages/🦀️rust. The handwritten text mutation encoder lacked an exhaustive arm, its decoder lacked the corresponding tag, and the mutations unit test kind-name match lacked the new variant. Root was notified while actively updating these files; recheck current contents rather than assuming these observations remain unresolved.

The mutation KINDS list and Base oracle mutation-kind list also lacked set-worksheet-pane. The mutation schema union already references the new schema, and the editor command action roster and explicit command binary tags 10/11 include the pane commands.

The binary mutation codec is generic Semio Pack over ToValue/FromValue; no separate handwritten mutation tag dispatch was found there. It still needs binary and text round-trip tests for all edit variants, particularly RestorePane with an XML node, and mounted apply/undo tests. Static inspection is not a full Cargo compilation and does not establish derive support or real Store publication.
