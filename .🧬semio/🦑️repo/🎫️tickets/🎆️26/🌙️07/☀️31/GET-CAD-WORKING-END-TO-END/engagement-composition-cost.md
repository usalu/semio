# CAD Engagement Projection Cost

Each mounted window engagement request formerly built a full `CadPlayView`, which composed and read every pane's child model even though the chrome builder used only the current window transient, config-derived runtime, selection count and presentation axes. The engagement builders now accept those exact inputs. The request-context path counts selected IDs directly, without copying the interaction snapshot; pane routing, transient selection, prompts, localized labels and action descriptors remain in the same builder.

The existing all-four-window and selected-count checks remain, and a focused regression exercises an active Building session versus Shape in English and German. No Cargo or browser job was started for this change. This removes redundant rendering work and makes no claim about the archive load's record budget.
