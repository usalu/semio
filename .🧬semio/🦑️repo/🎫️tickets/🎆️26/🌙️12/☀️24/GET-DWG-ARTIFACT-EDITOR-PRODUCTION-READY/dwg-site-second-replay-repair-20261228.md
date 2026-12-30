# DWG site registration replay repair — 2026-12-28

The live site registry had seven root site objects, including newer `process`, but no `dwg`. Frozen outer cut `5e001d52ae6f` contained the exact root-level `dwg` entry for `dwg.semio-tech.com`. Under a narrow claim and exact old SHA-256 guard, restored that entry's original JSON text, compared the resulting parsed object to the complete live registry plus the captured DWG object, and retained every pre-existing site. Live SHA-256 changed from `f90c41e328273d00e2c928fd39ba2acb021077d17044117a6d0fd2e4c99ca649` to `77ad315041609523557126abcdae0b3b73e7e07a2f3a35d744b59654f94eb574`.

The existing schema/Pages test was red (`20261228T074617866Z-43893-79waed`) and green after repair: 1/1 test, 22 assertions (`20261228T074638092Z-44707-ym75t8`). The registry claim stays held for the coordinator's browser-cut boundary. This does not establish a produced or published release.
