/** 🔎️ Captures a failing secondary session before its owner closes it. */
export async function secondaryFailureEvidence(session) {
  let text;
  try { text = (await session.text()).slice(0, 2000); }
  catch (error) { text = null; }
  return { console: session.console.map(row => ({...row})), text };
}
