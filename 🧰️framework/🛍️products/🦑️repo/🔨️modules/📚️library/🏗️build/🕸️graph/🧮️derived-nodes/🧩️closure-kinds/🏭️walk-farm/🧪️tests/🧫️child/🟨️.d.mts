/** 🧫️ The deriver a law puts in a walk child instead of the inference: a pure function of the question, with a question that kills a child (`crash`, a plain failure when asked in the test process), one that fails (`fail`) and one that never answers (`slow`); its `recipe` walks a shared closure entry, burning `burn` milliseconds of processor like a TypeScript parse does. */
export function openDeriverV1(root?: any): Promise<{
    (row: any): Promise<{
        fact: string;
        parts: {
            kind: string;
            path: string;
            fact: string;
        }[][];
    }>;
    recipe(recipe: any): Promise<{
        value: {
            recipe: any;
            walked: boolean;
        };
        rows: {
            kind: string;
            path: string;
            fact: string;
        }[];
        layers: {
            kind: string;
            path: string;
            fact: string;
        }[][];
        sidecar: {
            facts: {
                row: {
                    kind: string;
                    path: string;
                    fact: string;
                };
            }[];
            members: string[][];
        };
    }>;
}>;
