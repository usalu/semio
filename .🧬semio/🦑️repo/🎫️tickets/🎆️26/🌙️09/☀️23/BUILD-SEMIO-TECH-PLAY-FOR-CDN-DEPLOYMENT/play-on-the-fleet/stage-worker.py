import os,hashlib,json
R="/Users/ueli/Documents/semio/";N="shard-worker-stays-on-its-page-stage";S=os.path.expanduser("~/.local/share/semio/")+N;assert not os.path.exists(S)
D="🧰️framework/🔨️modules/🎭️actor/🧵️shard-runtime/"
t=open(R+D+"🟦️.ts",encoding="utf8").read()
def once(t,a,b):
    assert t.count(a)==1,(t.count(a),a[:70]);return t.replace(a,b)
t=once(t,'import { publishedPageUrl } from "../../🖼️assets/🌐️published-page/🟦️.ts";','import { publishedPageUrl, readPublishedPageOrigins, readRuntimeBasePath } from "../../🖼️assets/🌐️published-page/🟦️.ts";')
t=once(t,''' * reachable from a browser session without a second build. */
export function shardWorkerUrl(): string {
  return stampShardWorkerDiagnostics(publishedPageUrl(SHARD_WORKER_URL));
}''',''' * reachable from a browser session without a second build. The URL always stays on the page's own host, because a browser refuses
 * a worker script of another one; of the CDN page that publishes the modules only its folder is taken over.
 * @see https://html.spec.whatwg.org/multipage/workers.html#dom-worker
 * @see ./🧪️tests/🔣️.json */
export function shardWorkerUrl(origins: Readonly<Record<string, string>> = readPublishedPageOrigins(), base: string = readRuntimeBasePath()): string {
  const path = publishedPageUrl(SHARD_WORKER_URL, origins, "/").replace(/^https?:\\/\\/[^/]+/iu, "");
  return stampShardWorkerDiagnostics(publishedPageUrl(path, {}, base));
}''')
W="/🔌️plugin-modules/🧵️shard/🟨️shard-worker.js";M="https://modules.assets.semio-tech.com"
corpus={"version":1,"description":"🧵️ Where a page finds its shard worker: always on its own host, below the runtime base route and the folder of the CDN page that publishes the modules.","worker":W,"cases":[
 {"name":"no CDN page","origins":{},"base":"/","page":"http://localhost:6033/","expected":W},
 {"name":"below a sub-path","origins":{},"base":"/sub/","page":"https://example.test/sub/","expected":"/sub"+W},
 {"name":"modules on another host","origins":{"/🔌️plugin-modules":M},"base":"/","page":"https://play.semio-tech.com/","expected":W},
 {"name":"modules on another host, origin with a slash","origins":{"/🔌️plugin-modules":M+"/"},"base":"/","page":"https://play.semio-tech.com/","expected":W},
 {"name":"modules in a release folder of another host","origins":{"/🔌️plugin-modules":M+"/r/0123456789abcdef"},"base":"/","page":"https://play.semio-tech.com/","expected":"/r/0123456789abcdef"+W},
 {"name":"release folder below a sub-path","origins":{"/🔌️plugin-modules":M+"/r/0123456789abcdef"},"base":"/sub/","page":"https://example.test/sub/","expected":"/sub/r/0123456789abcdef"+W},
 {"name":"other families do not matter","origins":{"/mesh":"https://media.assets.semio-tech.com/r/ffff"},"base":"/","page":"https://play.semio-tech.com/","expected":W}]}
test='''import { expect, test } from "bun:test";
import { join } from "node:path";
import corpus from "./🔣️.json" with { type: "json" };
import { SHARD_WORKER_URL, shardWorkerUrl } from "../🟦️.ts";

/** 🧵️ The shard worker is asked from the page's own host, whatever host publishes the modules: the language-neutral corpus is checked here and by the Python model this test starts (`🐍️.py`, urllib). */
test("the shard worker stays on the host of its page", () => {
  expect(SHARD_WORKER_URL).toBe(corpus.worker);
  for (const row of corpus.cases) {
    const url = shardWorkerUrl(row.origins as Record<string, string>, row.base);
    expect(url, row.name).toBe(row.expected);
    expect(new URL(url, row.page).origin, row.name).toBe(new URL(row.page).origin);
  }
});

test("the independent model agrees on every case", () => {
  const model = Bun.spawnSync(["python3", "-I", join(import.meta.dir, "🐍️.py"), join(import.meta.dir, "🔣️.json")]);
  expect(model.stderr.toString()).toBe("");
  expect(model.exitCode).toBe(0);
});
'''
py='''"""🧵️ Independent model of shardWorkerUrl: joins base route, folder of the modules page and worker path with urllib alone and checks that the result stays on the page's host. usage: 🐍️.py CORPUS.json (exit 0 when every case holds)"""
import json
import sys
from urllib.parse import urljoin, urlsplit

corpus = json.load(open(sys.argv[1], encoding="utf8"))
wrong = []
for row in corpus["cases"]:
    pages = [origin for route, origin in row["origins"].items() if corpus["worker"].startswith(route + "/")]
    folder = urlsplit(pages[0]).path.rstrip("/") if pages else ""
    url = row["base"].rstrip("/") + folder + corpus["worker"]
    if url != row["expected"] or urlsplit(urljoin(row["page"], url))[:2] != urlsplit(row["page"])[:2]:
        wrong.append(row["name"])
if wrong:
    sys.exit("differs: " + ", ".join(wrong))
'''
new={D+"🟦️.ts":t,D+"🧪️tests/🟦️.ts":test,D+"🧪️tests/🔣️.json":json.dumps(corpus,ensure_ascii=False,indent=2)+"\n",D+"🧪️tests/🐍️.py":py}
bases={}
for q,x in new.items():
    d=f"{S}/tree/{q}";os.makedirs(os.path.dirname(d),exist_ok=True);open(d,"w",encoding="utf8").write(x);bases[q]=hashlib.sha256(open(R+q,"rb").read()).hexdigest() if os.path.exists(R+q) else None
json.dump({"version":1,"id":N,"lane":"agent","title":"The shard worker is asked from the page's own host: every split release built since 22 November asks another host for it, which a browser refuses","bases":bases,"deletes":[]},open(S+"/stage.json","w"),ensure_ascii=False,indent=1)
print({k[-24:]:bool(v) for k,v in bases.items()})
