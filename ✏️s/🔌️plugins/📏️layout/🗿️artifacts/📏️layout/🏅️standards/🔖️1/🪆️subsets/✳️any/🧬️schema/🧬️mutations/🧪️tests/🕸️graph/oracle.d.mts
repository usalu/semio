import type corpus from "../../../../🧪️tests/🧫️fixtures/🕸️graph/🔣️.json";

type GraphCase = (typeof corpus.cases)[number];
type Story = { content: string; styleRuns: { start: number; end: number }[] };

export function spliceStory(story: Story, payload: { offset: number; delete: number; insert: string }): Story | null;
export function projectMutation(before: GraphCase["before"], mutation: GraphCase["mutation"]): GraphCase["after"];
export function verifySemanticGraph(input: typeof corpus): { cases: number; accepted: number; refused: number; wordCases: number };
