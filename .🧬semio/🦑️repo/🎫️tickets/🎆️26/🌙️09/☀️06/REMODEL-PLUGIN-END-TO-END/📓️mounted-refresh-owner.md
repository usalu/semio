# Mounted refresh owner routing

The live `ArtifactApp` and `ArtifactEditor` contracts both declare `mounted_ui_refresh_panel` and `take_mounted_ui_refresh_panel`, taking the original `ArtifactInstanceOperationOwnerHandle`. `EditorApp<E>` forwards both methods to `E`; the existing surface fixture law checks owner identity, instance isolation, panel matching and one-time consumption. These declarations are present in the shared worktree after model check 62 captured the missing-method error.

Remodel Frames does not require the optional panel hook for thumbnail publication. Its `EditorGallery` adapter supplies `frames::REMODELING_PLAY_BODY_FRAMES` as `BODY_KEY` to the shared `PhotoPreviewWork`, which emits a retained `UiDirtyScope::Partial` with that body in `window_bodies` after insertion. The panel hook remains available for an editor that owns panel-specific refreshes. The new live source has not yet been recompiled.
