# Quiz submitted rendering order on cut 2760

The historical en scored-quiz assertion expected Mercury is closest to the sun, while the staged respondent already displayed the saved confirmation, score and verdict marks without that text. On frozen cut 2760c14b2dd4, Try Phase::Submitted builds the default focused confirmation, then the score and score result, then each checked verdict and its selected feedback in one rendering pass. The two-question case is far below the 64-row cap. No deterministic ordering or confirmation-focus mismatch was found by this trace.

The current live journey authors, saves, reloads and asserts both selected verdict texts and excludes the opposite feedback. The snapshot does not contain its external journey directory, so this live test is not a frozen-cut witness. Actual scheduling and packaged behavior remain unverified. No browser, build or source change was made.
