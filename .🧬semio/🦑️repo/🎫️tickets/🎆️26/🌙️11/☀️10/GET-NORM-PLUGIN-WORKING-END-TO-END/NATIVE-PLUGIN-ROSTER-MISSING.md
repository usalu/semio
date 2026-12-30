# Missing native plugin roster sources

The live directory client declares `📇️directory/🔌️client/📇️native-plugin-roster/🦀️.rs` and re-exports `VerifiedSpaceNativePluginPackageV1`; that directory is absent. The directory schema also declares an absent `📇️directory/🧬️schema/📇️native-plugin-roster/🦀️.rs`. The unit test root includes an absent `📇️native-plugin-roster.rs`, and the existing credential test references an absent `🔣️native-package.json` fixture.

The existing credential test expects typed `NativePluginPackageV1`, `NativePluginRosterV1` and `SpaceNativePluginRosterV1`; authenticated bearer transport; a component receipt checked before descriptor/component fetch; stale and missing responses; tampered receipt/component rejection; and pre-cancelled no-request behavior. `DirectoryClient` already owns authenticated credentials, bounded HTTP and cancellation, while `semio_plugin_component_receipt::ComponentReceiptV1` is the referenced typed receipt authority. The missing implementation must use those real contracts; the test does not authorize inventing verification behavior.

The local claim listing returned no live claims but warned that its store was incomplete. A replica status query did not complete and was cancelled; no trustworthy owner or recoverable source was established. No source was reconstructed or edited and no build was run.
