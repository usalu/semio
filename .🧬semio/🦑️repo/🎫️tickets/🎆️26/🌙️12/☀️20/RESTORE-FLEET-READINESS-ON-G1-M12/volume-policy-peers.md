# Volume Policy Peer Checks

Read-only mesh reads on g1-m02, g1-m03, g1-m14, and g1-server all reported the volume policy missing. Its indexed JSON still has the fields the live importer uses. A local exclusive-create attempt was queued behind memory admission and cancelled before execution, since an old absence observation is not a safe basis for a delayed write in this replicated tree. The policy was not written by this attempt. A safe repair still needs to establish the current authoritative intended content at the moment of publication and preserve concurrent work.
