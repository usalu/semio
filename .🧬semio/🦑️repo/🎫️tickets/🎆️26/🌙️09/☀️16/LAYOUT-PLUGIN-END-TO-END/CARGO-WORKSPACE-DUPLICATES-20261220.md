# Cargo Workspace Duplicate Members

Hub preparation refused the root Cargo contribution because the leases command member appeared twice. A census found a second duplicate root member for the serve command. The redundant entries were removed, retaining one existing path for each; both paths resolve to their package manifests.

Bun parsed all 295 discovered workspace manifests and found no remaining exact duplicates in members, excludes or authored repository exclude-patterns. The actual `parseCargoWorkspaceContribution` accepted the root contribution with 981 members. No Cargo build was started.
