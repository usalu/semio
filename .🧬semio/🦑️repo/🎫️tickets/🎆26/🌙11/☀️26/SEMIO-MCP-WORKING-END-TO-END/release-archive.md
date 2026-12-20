# Native Release Archive

The generic native release packager now retains `.exe` for Windows targets and accepts named auxiliary files. The MCP publisher includes its authored host driver and operation policies as `host-driver-policy.json` and `host-operation-policy.json` beside the executable. Plugin catalog and model authorities remain external.

The language-neutral release fixture specifies archive members for Windows, Linux, and macOS. The regression creates real tarballs and independently lists and extracts members with the system tar tool. `repo test-file` did not complete. The pinned Bun runtime passed the regression (1 test, 19 assertions). A real archive made with the retained prototype binary and authored policies was extracted, then launched from its extracted directory with both policy flags; an MCP initialize request returned a successful response and exit status 0. No new binary was compiled.
