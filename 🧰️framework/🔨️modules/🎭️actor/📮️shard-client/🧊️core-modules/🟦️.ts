/** 🗄️ The compiled core modules of one realm: a page holds the modules its shard workers compiled and seeds them into later activations with the same memory grant. Each shard worker compiles a served core module once per grant.
 * @see ./🧬️schema/🔣️.json
 * @see ../../../../🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🔌️actor-loading-and-replies/🟦️.ts */

/** 🌱️ A compiled core module handed from one realm to another (structured clone of a `WebAssembly.Module` shares its compiled code): the served URL it was compiled from and the module. */
export type ShardCoreModuleSeed<Module = WebAssembly.Module> = readonly [url: string, module: Module];

/** 🧊️ Core modules keyed by their served URL and exact memory grant: the first holder compiles (or adopts a seed), every further holder shares the same module, and the entry is dropped with its last holder so the module, its code and every instance closure that referenced it become collectable.
 * Self-contained on purpose: the generated shard worker embeds this class's source text. */
export class ShardCoreModules<Module = WebAssembly.Module> {
  readonly compile: (url: string, memoryBytes: number | null) => Promise<Module>;
  readonly entries = new Map<string, { readonly url: string; readonly memoryBytes: number | null; readonly module: Promise<Module>; ready: Module | undefined; readonly holders: Set<string> }>();
  compilations = 0;

  constructor(compile: (url: string, memoryBytes: number | null) => Promise<Module>) {
    this.compile = compile;
  }

  /** 🧲️ Holds `url` for `holder`: an existing entry is shared, a seed is adopted without compiling, otherwise the module is compiled once. A failed compilation leaves no entry behind. */
  acquire(holder: string, url: string, seed?: Module, memoryBytes: number | null = null): Promise<Module> {
    const key = `${memoryBytes}:${url}`;
    let entry = this.entries.get(key);
    if (entry === undefined) {
      if (seed === undefined) this.compilations += 1;
      const created = { url, memoryBytes, module: seed === undefined ? this.compile(url, memoryBytes) : Promise.resolve(seed), ready: seed, holders: new Set<string>() };
      created.module.then((module) => { created.ready = module; }, () => { if (this.entries.get(key) === created) this.entries.delete(key); });
      this.entries.set(key, created);
      entry = created;
    }
    entry.holders.add(holder);
    return entry.module;
  }

  /** 🧹️ Drops every hold of `holder` and answers the URLs whose last holder it was. */
  release(holder: string): string[] {
    const released: string[] = [];
    for (const [key, entry] of this.entries) {
      if (!entry.holders.delete(holder) || entry.holders.size > 0) continue;
      this.entries.delete(key);
      released.push(entry.url);
    }
    return released;
  }

  /** 🌾️ The compiled modules held for the recipient's exact memory grant. */
  seeds(memoryBytes: number | null = null): ShardCoreModuleSeed<Module>[] {
    const seeds: ShardCoreModuleSeed<Module>[] = [];
    for (const entry of this.entries.values()) if (entry.memoryBytes === memoryBytes && entry.ready !== undefined) seeds.push([entry.url, entry.ready]);
    return seeds;
  }

  /** 🔢️ How many holders share `url` at the specified memory grant. */
  holders(url: string, memoryBytes: number | null = null): number {
    return this.entries.get(`${memoryBytes}:${url}`)?.holders.size ?? 0;
  }
}
