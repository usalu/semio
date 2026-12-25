"""🔑️ Independent Python oracle of the refusal hold key: `read` for GET and HEAD, `write` for every other method, then the origin of the URL (scheme, host, port unless it is the default of the scheme). `python3 🐍️.py` rewrites the vectors, `--check` fails when they are stale."""
import importlib.util,json,pathlib,sys,urllib.parse

HELPER = "🧰️framework/🔨️modules/🧪️test/🧫️fixture-update/🐍️.py"
SPEC = importlib.util.spec_from_file_location("fixture_update", next(folder / HELPER for folder in pathlib.Path(__file__).resolve().parents if (folder / HELPER).is_file()))
fixtures = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(fixtures)

HERE=pathlib.Path(__file__).resolve().parent
ASKS=[("GET","http://192.168.178.70:6094/ac/aa"),("head","http://192.168.178.70:6094/cas/bb"),("PUT","http://192.168.178.70:6094/ac/aa"),("GET","http://192.168.178.70:6095/status"),("POST","http://192.168.178.70:6095/v1/workers"),("GET","https://Cache.Local:443/ac/aa?x=1"),("GET","http://cache.local:80/")]
DEFAULTS={"http":80,"https":443}

def key(method,url):
    parts=urllib.parse.urlsplit(url)
    port="" if parts.port in (None,DEFAULTS[parts.scheme]) else f":{parts.port}"
    return f"{'read' if method.upper() in ('GET','HEAD') else 'write'}:{parts.scheme}://{parts.hostname}{port}"

def build():
    return {"asks":[{"method":m,"url":u,"key":key(m,u)} for m,u in ASKS]}

if __name__=="__main__":
    try:
        fixtures.expect_fixture(str(HERE/"🔣️.json"),json.dumps(build(),indent=1)+"\n")
    except fixtures.FixtureMismatch as mismatch:
        sys.exit(str(mismatch))
