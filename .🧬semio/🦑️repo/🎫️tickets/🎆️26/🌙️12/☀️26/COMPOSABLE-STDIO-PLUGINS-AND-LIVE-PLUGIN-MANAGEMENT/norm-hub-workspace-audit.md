# Norm Hub workspace dependencies

The Hub Cargo lock refresh stopped on missing inherited Norm app dependencies in run 20261229T192156149Z-86465-man6c1. The Norm composition inherits eight app package names absent from the Hub workspace: editor and viewer for DIN 16798, DIN 4108, ISO 16757 and VDI 3805. Each now points to its uniquely matching authored Cargo manifest under the Norm composition.

Independent SQLite/TOML proof 20261229T192929411Z-52455-sj1ngx checked all 42 Norm inherited dependencies in the composition subtree: each workspace entry has a path to a manifest whose package name matches. No Hub lock update or compiler run was initiated in this repair; the coordinated release owner handles the lock refresh.
