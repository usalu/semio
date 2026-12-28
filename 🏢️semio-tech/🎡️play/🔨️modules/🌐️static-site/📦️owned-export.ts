export const ENERGY_BUNDLE_TARGET = "@semio-tech/framework-os-dev:build-local-bundle-energy-react-release";

/** 📦️ Publishes only after the declared bundle producer has succeeded. */
export async function buildAndExportEnergyV1<T>(run: (target: string) => Promise<void>, publish: () => Promise<T>): Promise<T> {
  await run(ENERGY_BUNDLE_TARGET);
  return publish();
}
