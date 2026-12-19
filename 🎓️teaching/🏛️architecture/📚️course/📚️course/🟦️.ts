/** 📚️ The architecture course as the site's material: the course, the index of the quizzes it names, and where the body of each quiz comes from — all of it a chunk of its own that is fetched while the page already shows, so the entry carries none of it: no solution, no index, not even the list of the bodies.
 * @see ./🧩️pieces/🟦️.ts — the material and how it is cut into pieces
 * @see ../🟦️.ts — the entry that hands this material to the quiz */
import type { CourseMaterialSource } from "@semio-tech/course-react";

/** 📥️ Fetches the course and the index of the quizzes it names, in course order; a quiz's body is fetched through the material when the quiz is in play. */
export const loadArchitectureCourseMaterial: CourseMaterialSource = () => import("./🧩️pieces/🟦️.ts").then(({ loadPiecedMaterial }) => loadPiecedMaterial());
