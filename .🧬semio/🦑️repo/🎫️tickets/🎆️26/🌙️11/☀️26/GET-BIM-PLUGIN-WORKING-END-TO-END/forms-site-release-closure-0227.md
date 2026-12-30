# Forms site source closure on 28 December

The canonical BIM build `20261228T010152354Z-66530-rt6cvx` finished graph owner verification and exited 1 in the resident plan stage. Its absolute captured root `/Users/ueli/.l/3f08/s/repo-5` lacked `✏️s/🧑‍💻dev/🎭️variants/📋️forms/🌐️site/🔣️.json`. Its manifest lacked that path too. The live Forms contributor already declared the same site, and the site's directory was absent from live. The 28-contribution audit found this as the only absent site declaration or referenced art file in the examined captured and live inventories (`20261228T022401386Z-33968-vgbbce`).

Two authorized peers held complete Forms site pairs under the identical 369-byte contribution SHA-256 `ec320eb7b24761e9ec66f13ad45406d85115be0ecf23ee572ea20eef3c2cac59`. g1-m11 and g1-m18 held distinct authored variants. g1-m18 held the later pair by six minutes and included the authored static-local storage declaration. Its unmodified site and icon were recovered, and each binary was checked against its peer's byte count and hash. The existing declaration reference and both icon uses were checked before the icon and then the site were created exclusively. That preserves concurrent files.

- Forms declaration SHA-256 `55354ca885e5567819ae74bd410a532ac8fea6a17bd97938ed66203a7b59475d`
- Forms icon SHA-256 `896fea1773127eb5fcb991d01dbb49303f7af656a0e37a35d378219d05e12082`

The recovery receipt is `20261228T022520877Z-37931-siufs4`. The publication suite now parses every declared variant contributor, independently checks each reachable site against the Ajv schema, and verifies its icon and pictures. The combined publisher and BIM contribution suites passed 45/45 in `20261228T022633992Z-41244-p7t7bj`.

The managed BIM release was restarted as `20261228T022542257Z-38867-h9ekxk` so its new capture can include the restored Forms site. The native test compile remained on its existing capacity request. Packaging, real browser acceptance, benchmark measurement and install are pending.

The final regression also checks the declared Vite configuration and browser entry for each contributor. A bounded live audit found all 73 distinct entry and site paths across the 28 contribution declarations (`20261228T022750806Z-44540-5eguot`). The updated complete site suites passed 45/45 in `20261228T022811140Z-45384-0jllsa`.
