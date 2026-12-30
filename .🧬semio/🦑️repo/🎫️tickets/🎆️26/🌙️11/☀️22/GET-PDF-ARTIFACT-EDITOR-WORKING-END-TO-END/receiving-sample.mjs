/** 🛬️ Keeps the first and latest native receiving trace per exit and exactness. */
export function receivingSample() {
  const groups = new Map();
  return {
    accept(line) {
      const match = /\[TRACE\] receiving exit=receiving:([a-z0-9-]+) admitted=(?:Some\((?:true|false)\)|None) exact=(true|false)\b/u.exec(line);
      if (!match) return false;
      const exit = match[1];
      const exact = match[2] === "true";
      const key = `${exit}/${exact}`;
      const held = groups.get(key);
      const witness = line.slice(0, 2048);
      if (held) {
        held.count++;
        held.last = witness;
      } else if (groups.size < 32) {
        groups.set(key, { exit, exact, count: 1, first: witness, last: witness });
      }
      return true;
    },
    rows() { return [...groups.values()]; },
  };
}
