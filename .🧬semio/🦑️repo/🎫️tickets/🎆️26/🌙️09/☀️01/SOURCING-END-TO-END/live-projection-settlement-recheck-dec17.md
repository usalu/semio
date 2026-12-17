# Live projection and settlement recheck

The previously absent live `semio-plugin-decl-projection` manifest now exists under `💻️os/🔨️modules/🔌️plugin/📜️declaration/👷️job/📸️projection/📦️packages/🦀️rust`. Its specified library source exists and all seven declared dependency directories exist. This is a path-presence check, not a Cargo metadata or compile verdict.

The live native schema matcher still holds `drive::Settlement`. The live drive now reexports `engine::source::key_frame::Settle` under that name; the underlying source defines public `Settle { Outcome, Request }`, matching the two variants used by the drive. This differs from the earlier live standalone-enum observation and statically resolves the specific ddb missing-type surface. It does not establish that the wider concurrent source graph compiles. The active c121 owner was untouched and no build or promotion was launched.
