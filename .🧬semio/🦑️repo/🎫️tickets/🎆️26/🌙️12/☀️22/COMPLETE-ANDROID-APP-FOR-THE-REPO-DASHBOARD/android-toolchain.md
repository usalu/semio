# 🛠️ Android toolchain and emulator

- Gradle 9.9.4, AGP 9.5.3, Kotlin 2.5.0, Temurin 21.0.13.1; compileSdk 37.1 (compose-bom 2026.12.00 needs it), targetSdk 37, minSdk 26.
- AGP and the Kotlin plugins are declared in the root build script so they share one classloader.
- The build directory must be ASCII: the unit-test JVM crashes on an emoji build directory. The project directory may stay where it is (verified with a minimal Compose probe).
- `Unknown canonical build owner` (blocker g1-m03-339): `📋️build-owners.json` had no row for the new project. Added with `reconcileBuildOwnerRegistry` scoped to the mobile folder; `repo run` is not yet re-verified.
- The mobile script and `android-build.sh` share `.cache/mobile/build.lock` (flock / LockFileEx).
- Emulator raises `-memory 2048` to 4096 MB for this image.
- First boot under memory pressure was still on the boot logo after about 8 minutes and adb said `unauthorized`. The host key was in place and the emulator sent it (`androidboot.qemu.adb.pubkey`), so an unfinished boot is the likely cause, not confirmed.
- `install-android` has not been run to completion on a booted device.
