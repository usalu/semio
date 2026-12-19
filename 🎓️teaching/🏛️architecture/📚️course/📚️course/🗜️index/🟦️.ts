/** 📇️ The index entries of the quizzes of the architecture course, keyed by their path from the architecture folder, as the course names them without its leading `../`: each is what the course lists of its quiz and the revision of its whole document, written by the build (`?quiz-index`), so the entry that loads the course never holds a solution.
 * @see ../../🏗️builder/🌐️vite/🗜️quiz-material/🟦️.ts — what writes them
 * @see ../🟦️.ts — the material that lists them in the course's order */
import type { QuizIndexEntry } from "@semio-tech/course";

const entries = import.meta.glob<QuizIndexEntry>("../../../**/❓️quiz/🔣️.json", { query: "?quiz-index", import: "default", eager: true });

export default Object.fromEntries(Object.entries(entries).map(([path, entry]) => [path.replace(/^(?:\.\.\/)+/u, ""), entry])) as Readonly<Record<string, QuizIndexEntry>>;
