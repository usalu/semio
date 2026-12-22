# MCP Staging Custody

At 02:21 UTC on December 21 the canonical live MCP `build.json` receipt and `dist/build` were absent. The native image retained the previous run's `published/8cd7c35cb43ff80f5f20/prototype` executable and metadata; that earlier artifact is not a successful receipt for current source. A fresh task with normal source and destination custody remains necessary.

The replacement stdio process PID 77635 was already active; its own `stage:catalog` request PID 77967 was queued, before its potential MCP staging. The official all-directory lease status showed no held or waiting product resource, but the live WFC2D Cargo request PID 79101 and the Browser `stage:boot-components` request were queued and two other Cargo grants held. This is not proof of an exclusive lane conflict or of enough memory and image room for another build. Starting a duplicate MCP host build could overlap the replacement staging. No build, storage or scheduling action was taken.
