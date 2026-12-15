/** 🧱️ Records a variant's setup, run and cleanup failures while allowing subsequent variants to execute. */
export async function runVariantIsolated(run: () => Promise<void>, close: () => Promise<void>, fail: (error: unknown) => void): Promise<void> {
  try {
    await run();
  } catch (error) {
    fail(error);
  } finally {
    try { await close(); } catch (error) { fail(error); }
  }
}
