# Derived workspace launch envelope

For an actual source workspace rooted at `/Users/ueli/.rb/rc-bdc1`, the documented root entry is invoked from that workspace root:

```sh
repo ./📜️script.ts components describe remodel --profile release --facet browser --snapshot-sources
```

The root entry takes WORKSPACE_ROOT from its own script URL. Without an inherited script invocation it obtains fresh capabilities for that root and uses the root command capacity wrapper; the component driver requires the issued invocation, matching checkout and release build mode. The snapshot requested by this command is a capture of the derived workspace, and a resulting receipt describes that workspace, not the live checkout or the original bdc cut. This is a proposed ordinary source-workspace launch, not an observed successful run.

`repo ./📜️script.ts --help` documents this root script route. `repo tools exec --cwd=... bun -- ...` is a registered-tool route, but its `--light` flag is for short queries; prefer the root entry and its normal capacity admission for a build. No tool or invocation authority should be fabricated.

Workspace root discovery requires `📋️project.json` and `package.json` declaring workspaces; `.git` is not a discovery marker. The root command dependency gate checks the installed JavaScript and required Python environment and invokes the repository’s `dependencies ensure` owner when missing or stale, using the clone root and lock inputs. The checkout snapshot source documents that its captures omit `.git`. These observations do not prove every downstream producer can operate without Git or that the clone’s dependency/tool stores are ready; let normal bootstrap validate rather than copying or forging a receipt.

The clone had not appeared at inspection while the owner was preparing it. No build, bootstrap, clone mutation or source execution was performed.
