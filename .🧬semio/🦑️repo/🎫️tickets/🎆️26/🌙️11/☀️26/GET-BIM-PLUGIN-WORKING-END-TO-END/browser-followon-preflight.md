# Browser Follow-On Preflight

After the isolated House gbXML phase has passed on the newly attested publication, one runner invocation can request the remaining phases in sequence by appending the following to the same verified `--url`, absolute `--source-root`, 64-hex `--source-cut`, absolute `--provenance`, 64-hex `--component-sha256`, and all relevant `--source` arguments used for that new publication:

```text
--ifc-reader installed --scenario house-viewer --scenario house --house-isolated ifc,glb,svg,bcf,pdf --scenario office --scenario demo-edited
```

The runner expands the House row into those five separate phases; it does not rerun gbXML. House Viewer, each House format and Office each request a 3,072 MB browser grant; edited Demo requests 2,048 MB. The phases run serially and each is independently capacity-admitted. Demo sets edit, archive re-import and camera checks. Each invocation verifies the publication before and after the phases and checks served receipt and manifest remain unchanged between phases. The run is not proof of the earlier gbXML phase unless that phase's own evidence passed separately against the same SHA/cut.

The installed IfcOpenShell reader is available only when this host's registered Python sees its provisioned site-packages. Bare `repo tools exec --light python` failed import in run `20261209T150247524Z-20324-8prqqp`; with `PYTHONPATH=/Users/ueli/Documents/semio/.cache/b/d/m/python/environments/workspace-1f94ceb9b14f4bba/lib/python3.14/site-packages`, run `20261209T150258829Z-20463-tgmx7o` resolved both module and distribution to `0.8.4.post1`. Supply that environment to the runner and use `--ifc-reader installed`; otherwise it selects the offline uv route. This is a read-only import/version check, not an IFC-file oracle result.

The browser smoke gives gbXML download up to 600 seconds and other downloads 150 seconds; individual startup/canvas waits are up to 180 seconds. The native CLI command framework declares a 300-second default timeout, but this inspection did not establish that it bounds every outer or nested tools/capacity invocation in this route. Any enclosing API/tool deadline and the actual managed launcher must be checked before interpreting a 300-second stop, and the long gbXML phase must be given its intended full interval. No browser, test or build was launched in this preflight.
