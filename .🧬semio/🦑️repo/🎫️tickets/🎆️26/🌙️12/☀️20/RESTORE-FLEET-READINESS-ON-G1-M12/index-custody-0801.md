# Git index custody at 08:01 UTC

The index checksum changed from `aa9de89d3e20e0ff6d26f8d3ce409a1af7476c5bfe2a76ab35922b6818a09851` to `f283e3ad3fbe16c193d408ba1a925b48edc5828e115c6d1f3f4d6338827f88a4`. The latter was read from one descriptor, copied under a new exclusive name outside the checkout, fsynced and rehashed. Both raw versions are held in the local recovery archive. Runs `20261227T080041988Z-631-gazw4a` and `20261227T080052804Z-1959-upbvva`.

Git parsed both archived indexes through the normal entry reader using optional locks disabled. All 382,934 staged entries matched by path, stage, object, mode and listing flag. The byte difference was outside these listed fields, and the writer responsible for the change was not identified. Run `20261227T080115315Z-3844-y7j4ys`.

A separate exact-path read of the shared store independently reconfirmed the g1-m12 published head SHA `279ae040a52761a317dcb45ba4fb1e813c42a6c63272fb77250d404fafb005bb` at 08:00:52 UTC. Run `20261227T080052764Z-1960-93yu1j`.
