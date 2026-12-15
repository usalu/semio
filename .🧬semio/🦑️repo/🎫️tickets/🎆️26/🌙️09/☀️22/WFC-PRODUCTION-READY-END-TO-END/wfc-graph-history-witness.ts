export function graphHistoryObserved(panel: boolean, body: boolean, edits: number, expected: number | null, previous: readonly string[] = [], actual: readonly string[] = []): boolean {
  return panel && body && edits >= 0 && (expected === null || edits === expected && actual.length > 0 && previous.every((label, index) => actual[index + 1] === label));
}
