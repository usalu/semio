const bin = "/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin";
const root = "/Users/ueli/.l/raster/o/3f08/c/p";
const lane = "/Users/ueli/.l/raster/o/3f08/x/p-3e0745ab/m/u/l/p-contrast-ui";
const processHandle = Bun.spawn([`${bin}/cargo`, process.env.CARGO_SUB || "build", "-j", process.env.JOBS || "6", "--locked", "--offline", "--manifest-path", `${root}/.cache/w/6fae2defda/🌎️hub/Cargo.toml`, "-p", "semio-hub-raster-component", "--lib", "--target", "wasm32-wasip2", "--profile", "release", "--keep-going", "--config", "/Users/ueli/.l/raster/keep-release-8/driver-profile.toml", ...process.argv.slice(2)], {
  cwd: root,
  env: { ...process.env, PATH: `${bin}:${process.env.PATH}`, CARGO_HOME: "/Users/ueli/.l/raster/o/3f08/x/p-3e0745ab/m/cargo/home", RUSTC: `${bin}/rustc`, RUSTC_WRAPPER: "", CARGO_TARGET_DIR: `${lane}/target`, CARGO_BUILD_BUILD_DIR: lane, CARGO_UNSTABLE_FEATURE_UNIFICATION: "true", CARGO_RESOLVER_FEATURE_UNIFICATION: "selected", CARGO_TERM_COLOR: "never", SEMIO_BUILD_MODE: "release" },
  stdin: "inherit",
  stdout: "inherit",
  stderr: "inherit",
});
process.exit(await processHandle.exited);
