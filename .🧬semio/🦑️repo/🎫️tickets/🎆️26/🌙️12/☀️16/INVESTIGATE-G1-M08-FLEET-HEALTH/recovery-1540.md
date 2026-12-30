# G1 M08 Recovery, 15:40

The fleet restart-ready gate ended build-agent 48324 but timed out after 30 seconds; the replica supervisor subsequently started replacement 52930. The replica remained live throughout. The live agent then failed to import createPressureCheckpointsV2 and chose the same incomplete fallback, whose runtime lacks the storage fixture. This is consistent with the tree still applying remote work, not evidence that the remote source is broken. Do not copy fixture files into the immutable fallback or replace the live tree.

Replica status at 15:39 reported 133,199 incoming paths and 1,220 locally retained overwritten files. The process advanced from 7 to 15 apply turns and refreshed its checkpoint. The local bounded conflicts record contained 1,000 entries, 206 with g1-m08 as loser; 205 said retrievable. The sole entry marked unretrievable had the same loser and base digest, so that record alone does not establish a lost new local edit. This bounded record is not a full audit of all work.

Continue monitoring replica catch-up, then retry the readiness role from a consistent live closure, address any persistent fallback snapshot capture failure with tests, and verify scheduler registration and retained-work integrity.
