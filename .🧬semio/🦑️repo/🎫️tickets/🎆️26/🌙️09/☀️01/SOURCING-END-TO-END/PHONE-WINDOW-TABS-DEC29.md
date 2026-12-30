# Phone window tabs in the shared renderer

The active phone tab strip now sizes the labelled tab buttons and selected tab’s Close control to the touch token and keeps the selected tab in view. Tabs retain their accessible English and German names. A mobile tab strip leaves out its drag handles; the shared close capability still controls whether Close is available. The current desktop controls, role selection and strip keyboard navigation were preserved.

A neutral fixture supplies both language label sets and four strip geometries. The actual Canvas mounts passed English and German action and accessible-name checks. PostCSS independently parsed the touch and strip declarations. A longstanding missing full-text hint on shared Tree data-row labels also failed the mounted file’s existing test. Those rows now use the existing ellipsized label helper and preserve their full title. All eight tests in the focused file passed.

The shared Layout already opens its phone panel onto a resolved leaf and retains keyboard close/focus behavior, so the older S26 panel implementation was not copied. Browser measurement of the phone tabs on an exact new Pages release is pending. The separate S26 window-chip clipping and developer-settings changes are outside this batch.
