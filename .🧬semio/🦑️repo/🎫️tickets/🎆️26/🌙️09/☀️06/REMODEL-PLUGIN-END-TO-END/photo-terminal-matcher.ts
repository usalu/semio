type Token = { receiver: number; operation: bigint; generation: bigint; sequence: number; attempt: number };
type Page = { token: Token; lane: number };
type Admission = { operation: string | null; generation: string | null };
export function photoTerminalEvidence(receiver: number, row: Admission, pages: readonly Page[], acks: readonly Token[]) {
  const belonging = pages.filter(page => page.token.receiver === receiver && String(page.token.operation) === row.operation);
  if (belonging.some(page => page.lane === 11)) throw new Error("photo operation published a fault");
  const same = (left: Token, right: Token) => left.receiver === right.receiver && left.operation === right.operation && left.generation === right.generation && left.sequence === right.sequence && left.attempt === right.attempt;
  const terminal = belonging.find(page => page.lane === 10 && acks.some(ack => same(ack, page.token)));
  const terminalGeneration = terminal ? String(terminal.token.generation) : null;
  return { terminal: terminal !== undefined, admissionGeneration: row.generation, terminalGeneration, generationChanged: terminalGeneration !== null && terminalGeneration !== row.generation };
}
