/** 💯️ Quiz scoring over the JSON transport of answers; the TypeScript twin of `🦀️.rs`. */

export interface ScoreDefinition { steps: { blocks: { id: string; kind: string; score?: { points: number; correct: unknown } }[] }[]; results?: { min: number; max: number; text: string }[] }
export interface FormsScore { points: number; maximum: number; result?: string }

const TEXT = new Set(["text", "longText", "email", "url", "phone", "calculated"]);
const folded = (text: string) => text.trim().toLowerCase();
type Answer = { questionId: string; value: unknown };

function answerIndex(answers: readonly Answer[]): Map<string, Answer> {
  const index = new Map<string, Answer>();
  for (const answer of answers) { const id = answer.questionId; if (!index.has(id)) index.set(id, answer); }
  return index;
}

function equal(left: unknown, right: unknown): boolean {
  if (Array.isArray(left)) return Array.isArray(right) && left.length === right.length && left.every((item, index) => equal(item, right[index]));
  if (left && typeof left === "object") {
    if (!right || typeof right !== "object" || Array.isArray(right) || Object.keys(left).length !== Object.keys(right).length) return false;
    return Object.entries(left).every(([name, value]) => Object.hasOwn(right, name) && equal(value, (right as Record<string, unknown>)[name]));
  }
  return left === right;
}

/** ✅️ Whether `value` is the correct answer: text ignores case and outer space, a selection ignores order. */
export function isCorrect(kind: string, correct: unknown, value: unknown): boolean {
  if (correct === null || correct === undefined || value === null || value === undefined) return false;
  if (TEXT.has(kind) && typeof correct === "string" && typeof value === "string") return folded(correct) === folded(value);
  if (kind === "multi" && Array.isArray(correct) && Array.isArray(value)) return correct.length === value.length && correct.every(item => value.some(other => equal(item, other)));
  return equal(correct, value);
}

/** 📋️ Right or wrong per scored question the response holds, in form order; one without a correct answer yet is left out. */
export function questionResults(definition: ScoreDefinition, answers: readonly Answer[]): { questionId: string; correct: boolean }[] {
  const index = answerIndex(answers);
  return definition.steps.flatMap(step => step.blocks).flatMap(question => {
    const answer = question.score && question.score.correct !== null ? index.get(question.id) : undefined;
    return answer ? [{ questionId: question.id, correct: isCorrect(question.kind, question.score!.correct, answer.value) }] : [];
  });
}

/** 🏅️ The score of one response against the current definition; `undefined` when it holds no scored question. */
export function score(definition: ScoreDefinition, answers: readonly Answer[]): FormsScore | undefined {
  const index = answerIndex(answers);
  let points = 0, maximum = 0, scored = false;
  for (const question of definition.steps.flatMap(step => step.blocks)) {
    const answer = question.score && index.get(question.id);
    if (!question.score || question.score.correct == null || !answer) continue;
    scored = true;
    maximum += question.score.points;
    if (isCorrect(question.kind, question.score.correct, answer.value)) points += question.score.points;
  }
  const result = definition.results?.find(range => points >= range.min && points <= range.max)?.text;
  return scored ? { points, maximum, ...(result === undefined ? {} : { result }) } : undefined;
}
