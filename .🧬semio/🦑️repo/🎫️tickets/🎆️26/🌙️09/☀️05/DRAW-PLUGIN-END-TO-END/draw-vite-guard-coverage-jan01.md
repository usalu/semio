# Vite guard coverage

The ordinary Vite build always executes the build operation inside withCompilerState, including when the compiler state directory is reused. It then always invokes publishViteAfterValidationV1, whose validation awaits beforePublish before any artifact staging. There is no separate cached final-output return path in this build function. A warm compiler state does not bypass the guard.

The Draw Vite source witness records transformed workspace inputs; it excludes dot paths, so the staged session in .cache is not recorded. Config-loader-only modules are evaluated before Vite's buildStart and are not captured by that transform witness. The existing catalog guard also did not cover the staged session.

The ordinary browser-build route now observes the prepared session after preparation and validates its retained artifact projection exactly matches the guarded current catalog. It also observes the selected contribution manifest, Vite config, authored browser entry and optional site data. The same guard checks their file identities and bytes, and those of both catalogs, immediately before publication. This does not add their hashes to the persisted Vite witness, and it does not attest the transitive imports used solely by the config loader. The full actual managed build remains necessary.

The neutral session-replacement and config-replacement tests fail before the corresponding guard behavior and pass afterward. Existing catalog and session tests also pass: eight tests, 29 assertions, run 20270101T122752711Z-93347-ozgw88. A read-only probe captured all real current Draw session/contribution/config/entry/site paths (20270101T122803015Z-94199-hjlyv1). No production Vite build was launched.
