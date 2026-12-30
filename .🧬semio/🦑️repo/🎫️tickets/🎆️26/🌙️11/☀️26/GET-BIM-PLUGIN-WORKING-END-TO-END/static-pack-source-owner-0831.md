# Static pack source owner

The live packer imported a missing extracted `admitStaticSiteArtifactSourceV1` owner. The exact authored source was recovered create-only from g1-m01, SHA-256 `7637433a9655981f8f4562ad3705517fc171b1e5f0bc85b391ea31d4dd9ae268`. Its immediate imports resolve in the live tree. It checks the artifact manifest owner and physical inventory, captures per-file digests through the shared artifact source API, and rechecks the inventory and contents at completion. The held R50 pack source predates this extraction and was not changed.

The failed live publisher/BIM/XLSX command was `20261228T082805594Z-88046-nq5wz4`. Following recovery, the publisher suite passed 44 tests in `20261228T083051942Z-1566-90wkl3`; explicit BIM and XLSX site suites passed four tests in `20261228T083103717Z-2183-wmk3wu`. The separate pack fixture and suite are owned by the parent.

The recovered owner exposes `verify(path, digest)` for bytes consumed while packing, but the live packer does not currently call it. Its final `recheck()` detects persistent source changes; a transient replacement restored before that recheck is not proved absent by these tests. The parent was informed to handle this separately in the packer-owned lane.
