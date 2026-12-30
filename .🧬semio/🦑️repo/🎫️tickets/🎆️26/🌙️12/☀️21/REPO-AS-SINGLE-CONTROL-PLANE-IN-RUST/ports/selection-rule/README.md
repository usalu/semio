# Selection rule (step 3)

`sh apply.sh` checks, `--apply` writes. Rule: `preferred: kernel-quota`, so macOS selects `mounted-image`, Linux and
Windows `directory-partition`.

- `🧭️selection` 4/4: expectations follow the fixture rows; the Python oracle lost a block that read `rustCaseSelection`
  and rows that exist in no schema, fixture or source; `🧩️builtin` lists the backends in declaration order.
- `🧭️dispatch` 3 pass, 1 skip, 1 fail: macOS row is `mounted-image`; three guarded entry points, not two. The failing
  law (facade names no backend) belongs to step 2.
- Removed `🍎️image/♻️reclaim/🧪️tests/🔣️cleanup.json` and `🔣️cleanup-schema.json`: no source reads them, and they
  describe the retired `losetup` and VHD design. **Removal: second reading by sync-ready.**
