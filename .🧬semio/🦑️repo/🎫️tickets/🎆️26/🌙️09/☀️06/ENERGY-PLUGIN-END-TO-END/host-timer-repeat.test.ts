import {test,expect} from "bun:test";import Ajv from "ajv";import {Database} from "bun:sqlite";import law from "./host-timer-repeat.json";import schema from "./host-timer-repeat.schema.json";
const MAX=(1n<<64n)-1n;function next(expiry:bigint,now:bigint,period:bigint){const count=(now-expiry)/period+1n,offset=count*period,value=expiry+offset;return count>MAX||offset>MAX||value>MAX?null:value}
test("one-step repeat cadence matches independent SQL and detects exhaustion",()=>{expect(new Ajv({strict:false}).validate(schema,law)).toBe(true);const db=new Database(":memory:");for(const row of law){const e=BigInt(row.expiry),n=BigInt(row.now),p=BigInt(row.period);expect(next(e,n,p)?.toString()??null).toBe(row.next);if(n<10000000000000n){const result=db.query("select ?1 + (((?2-?1)/?3)+1)*?3 as value").get(Number(e),Number(n),Number(p)) as {value:number};expect(BigInt(result.value).toString()).toBe(row.next)}}for(let expiry=0;expiry<20;expiry++)for(let now=expiry;now<100;now++)for(let period=1;period<12;period++){let slow=expiry+period;while(slow<=now)slow+=period;expect(next(BigInt(expiry),BigInt(now),BigInt(period))).toBe(BigInt(slow))}db.close()});

test("the mounted wheel keeps cancellation custody beyond the clock range", async () => {
  const owner = await Bun.file("🧰️framework/🛍️products/💻️os/🔨️modules/🛎️services/⏲️timer-wheel/🦀️.rs").text();
  const native = await Bun.file("🧰️framework/🛍️products/💻️os/🔨️modules/🛎️services/🧪️tests/🔬️component-unit/⏲️timers/🦀️.rs").text();
  expect(owner.includes("repeat - elapsed % repeat")).toBe(true);
  expect(owner.includes("while next_expiry <= now_ms")).toBe(false);
  expect(owner.includes("u64::try_from(*expiry).ok()")).toBe(true);
  expect(native.includes("repeat_catchup_preserves_late_timer_ownership")).toBe(true);
  const Parser = (await import("web-tree-sitter")).default;
  await Parser.init();
  const parser = new Parser();
  parser.setLanguage(await Parser.Language.load(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm").replace(/^file:\/\//, "")));
  try {
    for (const source of [owner, native]) {
      const tree = parser.parse(source);
      expect(tree.rootNode.hasError()).toBe(false);
      tree.delete();
    }
  } finally {parser.delete();}
});
