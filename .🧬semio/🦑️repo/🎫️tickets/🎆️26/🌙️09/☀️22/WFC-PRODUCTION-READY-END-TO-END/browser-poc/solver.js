(function (root) {
  function create(model, width, height, pins, seed) {
    const n = width * height, all = (1 << model.tiles.length) - 1;
    const directions = [[0,-1,0,2],[1,0,1,3],[0,1,2,0],[-1,0,3,1]];
    let state = seed >>> 0 || 0x6d2b79f5, domains = Array(n).fill(all), queue = [], decisions = [], status = "running", operations = 0, backtracks = 0;
    const rand = () => { state ^= state << 13; state ^= state >>> 17; state ^= state << 5; return state >>> 0; };
    const count = mask => { let c = 0; while (mask) { mask &= mask - 1; c++; } return c; };
    const choices = mask => model.tiles.map((_, i) => i).filter(i => mask & (1 << i));
    for (const [index, tile] of Object.entries(pins)) domains[Number(index)] = 1 << tile;
    queue = Array.from({length: n}, (_, i) => i);
    function recover() {
      while (decisions.length) {
        const d = decisions.pop();
        if (!d.remaining) continue;
        domains = d.domains.slice();
        const options = choices(d.remaining), chosen = options[rand() % options.length];
        d.remaining &= ~(1 << chosen);
        decisions.push(d);
        domains[d.index] = 1 << chosen;
        queue = [d.index];
        backtracks++;
        return;
      }
      status = "contradiction";
    }
    function step(budget = 500) {
      while (budget-- > 0 && status === "running") {
        operations++;
        if (operations >= 200000) { status = "limit"; break; }
        if (queue.length) {
          const index = queue.pop(), x = index % width, y = Math.floor(index / width);
          for (const [dx,dy,out,into] of directions) {
            const nx = x + dx, ny = y + dy;
            if (nx < 0 || ny < 0 || nx >= width || ny >= height) continue;
            const target = ny * width + nx;
            let allowed = 0;
            for (const a of choices(domains[index])) for (const b of choices(domains[target]))
              if (model.tiles[a].edges[out] === model.tiles[b].edges[into]) allowed |= 1 << b;
            if (allowed !== domains[target]) {
              domains[target] = allowed;
              if (!allowed) { recover(); break; }
              queue.push(target);
            }
          }
        } else {
          let index = -1, min = Infinity;
          for (let i = 0; i < n; i++) {
            const c = count(domains[i]);
            if (c > 1 && c < min) { min = c; index = i; }
          }
          if (index < 0) { status = "solved"; break; }
          const options = choices(domains[index]), chosen = options[rand() % options.length];
          decisions.push({index, remaining: domains[index] & ~(1 << chosen), domains: domains.slice()});
          domains[index] = 1 << chosen;
          queue.push(index);
        }
      }
      return {status, domains: domains.slice(), operations, backtracks};
    }
    return {step};
  }
  root.WfcPoc = {create};
})(typeof globalThis === "undefined" ? this : globalThis);
