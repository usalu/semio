"""📇️ The TypeScript head reader follows the fold version 3 layout: the revision chain of the horizon sits before the snapshot.
Run after window-flag. `--check`, `--root <tree>`."""
import pathlib, sys

root = pathlib.Path(sys.argv[sys.argv.index("--root") + 1] if "--root" in sys.argv else "/Users/ueli/Documents/semio")
history = root / "🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history"
reader = history / "📇️head/🟦️.ts"
suite = history / "🧪️tests/📇️head-record/🟦️.ts"
texts = {path: path.read_text() for path in (reader, suite)}
if "HistoryHeadHorizon" in texts[reader]:
    print("applied already")
    raise SystemExit

def replace(path, old, new):
    assert texts[path].count(old) == 1, (path.parent.name, old[:80], texts[path].count(old))
    texts[path] = texts[path].replace(old, new)

start = texts[reader].index("/** 📇️ The state of a current head:")
end = texts[reader].index("\n}\n", start) + 3
texts[reader] = texts[reader][:start] + '''/** 🔗️ One applied edit of the horizon: its id, its own digest and the revision chain up to and including it. */
export type HistoryHeadLink = { id: string; editDigest: Uint8Array; prefixDigest: Uint8Array };

/** 🪟️ The revision chain a head carries; `omittedTransitions` is a number only in the head of a load window. */
export type HistoryHeadHorizon = { before: Uint8Array; omitted: number; omittedTransitions: number | null; links: HistoryHeadLink[] };

/** 📇️ The fold version whose state layout this reader knows. */
export const HISTORY_FOLD_VERSION = 3;

/** 📇️ The last applied edits a head names one by one. */
export const HISTORY_HEAD_HORIZON = 16;

/** 📇️ The state of a current head: `fold version (u32 LE) | through (u64 LE) | revision [32] | position length (u64 LE) | position JSON | chain before [32] | omitted (u64 LE) | window flag (u8) | omitted transitions (u64 LE) | link count (u32 LE) | (id length (u32 LE) | id | edit digest [32] | prefix digest [32])* | snapshot pack`; a state of another fold version is no state. */
export function decodeHistoryHeadState(state: Uint8Array): { foldVersion: number; through: number; revision: Uint8Array; position: unknown; horizon: HistoryHeadHorizon; snapshot: Uint8Array } | null {
  const view = new DataView(state.buffer, state.byteOffset, state.byteLength);
  const text = new TextDecoder("utf-8", { fatal: true });
  let at = 0;
  const take = (length: number): Uint8Array => {
    if (length > state.length - at) throw new RangeError("history head state ends early");
    at += length;
    return state.slice(at - length, at);
  };
  const word = (): number => (take(4), view.getUint32(at - 4, true));
  const long = (): number => (take(8), Number(view.getBigUint64(at - 8, true)));
  try {
    const foldVersion = word();
    if (foldVersion !== HISTORY_FOLD_VERSION) return null;
    const through = long();
    const revision = take(32);
    const position: unknown = JSON.parse(text.decode(take(long())));
    const before = take(32);
    const omitted = long();
    const window = take(1)[0]!;
    const transitions = long();
    const count = word();
    if (window > 1 || count > HISTORY_HEAD_HORIZON) return null;
    const links = Array.from({ length: count }, () => ({ id: text.decode(take(word())), editDigest: take(32), prefixDigest: take(32) }));
    return { foldVersion, through, revision, position, horizon: { before, omitted, omittedTransitions: window === 1 ? transitions : null, links }, snapshot: state.slice(at) };
  } catch {
    return null;
  }
}
''' + texts[reader][end:]

start = texts[suite].index('  it("splits a current state into')
end = texts[suite].index("\n  });\n", start) + len("\n  });\n")
texts[suite] = texts[suite][:start] + '''  it("splits a current state into how far it follows the log, its revision, its position, its horizon and its snapshot", () => {
    const position = new TextEncoder().encode('{"except":["a"]}');
    const revision = new Uint8Array(32).fill(5);
    const before = new Uint8Array(32).fill(6);
    const edit = new Uint8Array(32).fill(7);
    const prefix = new Uint8Array(32).fill(8);
    const long = (value: number) => bytes(word(value), word(0));
    const state = (version: number, flag: number) => bytes(word(version), long(7), revision, long(position.length), position, before, long(4), [flag], long(2), word(1), word(1), [98], edit, prefix, [9, 8]);
    const head = { foldVersion: 3, through: 7, revision, position: { except: ["a"] }, snapshot: Uint8Array.from([9, 8]) };
    const links = [{ id: "b", editDigest: edit, prefixDigest: prefix }];
    expect(decodeHistoryHeadState(state(3, 0))).toEqual({ ...head, horizon: { before, omitted: 4, omittedTransitions: null, links } });
    expect(decodeHistoryHeadState(state(3, 1))).toEqual({ ...head, horizon: { before, omitted: 4, omittedTransitions: 2, links } });
    expect(decodeHistoryHeadState(state(1, 0))).toBeNull();
    expect(decodeHistoryHeadState(state(3, 2))).toBeNull();
    expect(decodeHistoryHeadState(bytes(word(3), long(7), revision, long(99), [1]))).toBeNull();
  });
''' + texts[suite][end:]

if "--check" in sys.argv:
    print("anchors hold")
    raise SystemExit
for path, text in texts.items():
    path.write_text(text)
print("applied")
