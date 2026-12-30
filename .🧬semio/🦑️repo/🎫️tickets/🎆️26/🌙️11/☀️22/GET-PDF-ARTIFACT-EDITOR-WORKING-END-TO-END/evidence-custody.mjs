/** 📦️ Saves optional record evidence while retaining any write failure across context closure. */
export async function closeWithEvidence(read, write, close) {
  let records;
  let readSucceeded = false;
  try {
    records = await read();
    readSucceeded = true;
  } catch {}
  let failed = false;
  let writeError;
  if (readSucceeded) {
    try { await write(records); }
    catch (error) { failed = true; writeError = error; }
  }
  try { await close(); }
  catch (error) { if (!failed) throw error; }
  if (failed) throw writeError;
}
