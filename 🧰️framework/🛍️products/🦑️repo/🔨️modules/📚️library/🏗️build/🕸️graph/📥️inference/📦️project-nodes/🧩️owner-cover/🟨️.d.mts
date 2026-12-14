type SelectionV1 = Readonly<{ selectedTargets?: readonly string[] | null; selectedInputs?: readonly string[] }>;
type PortableV1 = Readonly<{ digest: string; authority: readonly unknown[]; observations: readonly unknown[]; image: string }>;
/** 🗂️ The file beside a stored record that names its selection. */
export function ownerSelectionPathV1(cachePath: string): string;
/** ✍️ Names the selection of a stored record once. */
export function recordOwnerSelectionV1(cachePath: string, selection: SelectionV1): boolean;
/** 🔭️ The stored records of one owner whose selection is wider than the asked one at the same inputs. */
export function coveringOwnerSelectionsV1(directory: string, root: string, selection: SelectionV1): { key: string; cachePath: string; selectedTargets: readonly string[]; selectedInputs: readonly string[] }[];
/** 🎯️ The answer of a wide record for a narrower selection. */
export function projectOwnerValueV1(value: unknown, selectedTargets: readonly string[]): unknown;
/** 🪄️ Answers the record of a narrow selection from the record of a wider one. */
export function coverOwnerRecordV1(input: Readonly<{ directory: string; root: string; selection: SelectionV1; cachePath: string; keyOf: (selection: Readonly<{ selectedTargets: readonly string[]; selectedInputs: readonly string[] }>) => unknown; ports: Readonly<{ digestOf: (key: unknown) => string; exportRecord: (path: string) => PortableV1 | undefined; importRecord: (path: string, portable: PortableV1) => Promise<boolean> }> }>): Promise<{ key: string; cachePath: string; selectedTargets: readonly string[]; selectedInputs: readonly string[] } | undefined>;
